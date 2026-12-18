-------------------------- MODULE CodeRetirement ----------------------------
(***************************************************************************)
(* #115: one stable content ID in a profile. Each owner denotes the full   *)
(* bank/item/session/check/generation request, never reused after restart.  *)
(* An owner may be from another bank version. Retry reuses only a pending   *)
(* request. Replies can be lost, duplicated or late. Display is admission *)
(* of the item into a prompt, not the repainting of an existing frame.     *)
(* Safety only: abort or crash can waste an item. No fairness assumption.   *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets
CONSTANTS Owners, AfterCommit, UniqueOwner, MatchSuccess, MatchFailure,
          ConsumePermit, RecoverRetirement
VARIABLES issued, waiting, queued, retired, granted, success, refusal,
          displays, premature, staleSuccess, staleFailure

vars == <<issued, waiting, queued, retired, granted, success, refusal,
          displays, premature, staleSuccess, staleFailure>>

\* granted is a history variable, independent of the database's retired row.
TypeOK ==
    /\ issued \subseteq Owners /\ waiting \subseteq issued
    /\ Cardinality(waiting) <= 1 /\ queued \subseteq issued
    /\ retired \subseteq granted /\ granted \subseteq issued
    /\ success \subseteq issued /\ refusal \subseteq issued
    /\ displays \in 0..2 /\ premature \in BOOLEAN
    /\ staleSuccess \in BOOLEAN /\ staleFailure \in BOOLEAN

Init ==
    /\ issued = {} /\ waiting = {} /\ queued = {}
    /\ retired = {} /\ granted = {} /\ success = {} /\ refusal = {}
    /\ displays = 0 /\ premature = FALSE
    /\ staleSuccess = FALSE /\ staleFailure = FALSE

Request(o) ==
    /\ (waiting = {} /\ o \notin issued) \/ o \in waiting
    /\ issued' = issued \cup {o} /\ waiting' = {o}
    /\ queued' = queued \cup {o}
    /\ success' = IF AfterCommit THEN success ELSE success \cup {o}
    /\ UNCHANGED <<retired, granted, refusal, displays, premature, staleSuccess, staleFailure>>

\* A single transaction. Repeating the winning identity returns its receipt;
\* a conflicting check is refused even if the first check has been aborted.
Write(o) ==
    /\ o \in queued /\ queued' = queued \ {o}
    /\ IF retired = {} \/ o \in retired \/ ~UniqueOwner
       THEN /\ retired' = {o} /\ granted' = granted \cup {o}
            /\ success' = success \cup {o} /\ UNCHANGED refusal
       ELSE /\ refusal' = refusal \cup {o}
            /\ UNCHANGED <<retired, granted, success>>
    /\ UNCHANGED <<issued, waiting, displays, premature, staleSuccess, staleFailure>>

\* Replies stay available for replay. A different owner cannot consume the
\* current request, even when both are asking for the same snippet.
Deliver(o) ==
    /\ o \in success /\ waiting # {} /\ displays < 2
    /\ o \in waiting \/ ~MatchSuccess
    /\ displays' = displays + 1
    /\ premature' = (premature \/ (o \notin retired))
    /\ staleSuccess' = (staleSuccess \/ (o \notin waiting))
    /\ waiting' = IF ConsumePermit THEN {} ELSE waiting
    /\ UNCHANGED <<issued, queued, retired, granted, success, refusal, staleFailure>>

Refuse(o) ==
    /\ o \in refusal /\ waiting # {}
    /\ o \in waiting \/ ~MatchFailure
    /\ waiting' = {} /\ staleFailure' = (staleFailure \/ (o \notin waiting))
    /\ UNCHANGED <<issued, queued, retired, granted, success, refusal,
                   displays, premature, staleSuccess>>

Lose(o) ==
    /\ success' = success \ {o} /\ refusal' = refusal \ {o}
    /\ UNCHANGED <<issued, waiting, queued, retired, granted, displays,
                   premature, staleSuccess, staleFailure>>

Abort ==
    /\ waiting' = {}
    /\ UNCHANGED <<issued, queued, retired, granted, success, refusal,
                   displays, premature, staleSuccess, staleFailure>>

Restart ==
    /\ waiting' = {} /\ queued' = {} /\ success' = {} /\ refusal' = {}
    /\ retired' = IF RecoverRetirement THEN retired ELSE {}
    /\ UNCHANGED <<issued, granted, displays, premature, staleSuccess, staleFailure>>

Next == Abort \/ Restart \/ (\E o \in Owners :
    Request(o) \/ Write(o) \/ Deliver(o) \/ Refuse(o) \/ Lose(o))
Spec == Init /\ [][Next]_vars

DisplayAfterCommit == ~premature
OneOwner == Cardinality(granted) <= 1
FreshSuccess == ~staleSuccess
FreshFailure == ~staleFailure
AtMostOneDisplay == displays <= 1
RetirementPersists == granted \subseteq retired
=============================================================================
