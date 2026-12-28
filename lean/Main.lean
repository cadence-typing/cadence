import Calculus

/-!
# `cadence-calc`: Executable Lean 4 Calculus Oracle

Exposes the proved Cadence v2 Calculus of Practice functions via a tiny,
zero-dependency command-line interface so Rust differential tests execute the
exact proved Lean 4 definitions directly.

Usage:
  cadence-calc skill <attempts> <misses> <latency_excess_bps> <age_sessions>
  cadence-calc srs <rung> <due_day> <lapses> <today> <clean|mistake>
  cadence-calc pace <target_wpm> <observed_wpm> <acc_bps> <min_acc_bps> <raise_acc_bps>
  cadence-calc apportion <budget> <id:weight:min> ...
  cadence-calc select <count> <repeat_gap> <max_per_skill> <id:skill:score> ...
  cadence-calc ledger <scored_target_spec> <active_us> <event> ...
    where target spec uses `S:<codepoint>` or `I:<codepoint>` separated by `,`
    and events are `I:<codepoint>`, `BS`, `DW`, `AI`.
-/

open Calculus.Ledger
open Calculus.Skill
open Calculus.SRS
open Calculus.Schedule
open Calculus.Select
open Calculus.Pace

def parseNat! (s : String) : Nat :=
  s.toNat?.getD 0

def parseToken (s : String) : Option TargetToken :=
  match s.splitOn ":" with
  | ["S", cp] => some { ch := Char.ofNat (parseNat! cp), kind := .scored }
  | ["I", cp] => some { ch := Char.ofNat (parseNat! cp), kind := .indent }
  | _ => none

def parseEvent (s : String) : Option LedgerEvent :=
  match s.splitOn ":" with
  | ["I", cp] => some (.insert (Char.ofNat (parseNat! cp)))
  | ["BS"] => some .backspace
  | ["DW"] => some .deleteWord
  | ["AI"] => some .autoIndent
  | _ => none

def parseSpec (s : String) : Option ActivitySpec :=
  match s.splitOn ":" with
  | [i, w, m] => some { id := parseNat! i, weight := parseNat! w, minSec := parseNat! m }
  | _ => none

def parseCand (s : String) : Option Candidate :=
  match s.splitOn ":" with
  | [i, sk, sc] => some { id := parseNat! i, skill := parseNat! sk, score := parseNat! sc }
  | _ => none

def main (args : List String) : IO UInt32 := do
  match args with
  | ["skill", a, m, lat, age] =>
    let attempts := parseNat! a
    let misses := parseNat! m
    let latBps := parseNat! lat
    let ageS := parseNat! age
    let err := errorPosteriorBps attempts misses
    let exp := explorationBonus attempts
    let prio := priorityScore attempts misses latBps
    let dec := decayWeight prio ageS
    IO.println s!"{err} {exp} {prio} {dec}"
    return 0
  | ["srs", r, due, lap, today, outcome] =>
    let card : SrsCard := { rung := parseNat! r, dueDay := parseNat! due, lapses := parseNat! lap }
    let o : SrsOutcome := if outcome == "clean" then .clean else .mistake
    let next := stepCard card (parseNat! today) o
    IO.println s!"{next.rung} {next.dueDay} {next.lapses}"
    return 0
  | ["pace", t, o, a, minA, raiseA] =>
    let cfg : PaceConfig := { minAccBps := parseNat! minA, raiseAccBps := parseNat! raiseA }
    let next := stepPace (parseNat! t) (parseNat! o) (parseNat! a) cfg
    IO.println s!"{next}"
    return 0
  | "apportion" :: b :: rest =>
    let specs := rest.filterMap parseSpec
    let slots := apportion specs (parseNat! b)
    let out := String.intercalate " " (slots.map fun s => s!"{s.id}:{s.alloc}")
    IO.println out
    return 0
  | "select" :: cnt :: gap :: cap :: rest =>
    let cands := rest.filterMap parseCand
    let chosen := selectBlock cands (parseNat! cnt) (parseNat! gap) (parseNat! cap)
    let out := String.intercalate " " (chosen.map fun c => s!"{c.id}")
    IO.println out
    return 0
  | "ledger" :: targetSpec :: activeUs :: evArgs =>
    let tokens :=
      if targetSpec.isEmpty then [] else (targetSpec.splitOn ",").filterMap parseToken
    let evs := evArgs.filterMap parseEvent
    let final := runEvents (init tokens) evs
    let sc := scoredUnits final.target
    let att := firstAttempted final.firstOutcome
    let cor := firstCorrect final.firstOutcome
    let acc := accuracyBps cor att
    let wpm := netWpmX10 cor (parseNat! activeUs)
    IO.println s!"{final.cursor} {sc} {att} {cor} {acc} {wpm}"
    return 0
  | _ =>
    IO.eprintln "usage: cadence-calc <skill|srs|pace|apportion|select|ledger> ..."
    return 2
