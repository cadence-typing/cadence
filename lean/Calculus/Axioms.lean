import Calculus

-- Law I: Honest Measurement Algebra
#print axioms Calculus.Ledger.setFirst_write_once
#print axioms Calculus.Ledger.step_preserves_firstOutcome
#print axioms Calculus.Ledger.runEvents_preserves_firstOutcome
#print axioms Calculus.Ledger.autoIndent_neutral
#print axioms Calculus.Ledger.runEvents_counts_bounded
#print axioms Calculus.Ledger.accuracyBps_le_10000
#print axioms Calculus.Ledger.accuracyBps_monotone_correct
#print axioms Calculus.Ledger.netWpmX10_antitone_time
#print axioms Calculus.Ledger.netWpmX10_monotone_units
#print axioms Calculus.Ledger.summary_combine_assoc
#print axioms Calculus.Ledger.summary_combine_comm
#print axioms Calculus.Ledger.summary_combine_empty_left
#print axioms Calculus.Ledger.summary_combine_preserves_valid

-- Law II: Unified Skill Lattice & Recency Posterior
#print axioms Calculus.Skill.errorPosteriorBps_le_10000
#print axioms Calculus.Skill.errorPosteriorBps_antitone_clean
#print axioms Calculus.Skill.errorPosteriorBps_monotone_miss
#print axioms Calculus.Skill.decayWeight_antitone
#print axioms Calculus.Skill.decayWeight_le_self
#print axioms Calculus.Skill.decayWeight_halves
#print axioms Calculus.Skill.explorationBonus_pos_of_cold
#print axioms Calculus.Skill.priorityScore_pos_of_cold

-- Law III: Vacation-Safe Spaced Repetition
#print axioms Calculus.SRS.intervalFor_pos
#print axioms Calculus.SRS.intervalFor_monotone
#print axioms Calculus.SRS.mistake_resets_rung
#print axioms Calculus.SRS.early_clean_neutral
#print axioms Calculus.SRS.due_clean_promotes
#print axioms Calculus.SRS.rung_bounded
#print axioms Calculus.SRS.vacation_backlog_capped
#print axioms Calculus.SRS.fresh_practice_preserved
#print axioms Calculus.SRS.fifo_rank_drops

-- Law IV: Multi-Activity Fair Daily Scheduler
#print axioms Calculus.Schedule.apportion_sum_exact
#print axioms Calculus.Schedule.apportion_keeps_minimums
#print axioms Calculus.Schedule.apportion_monotone_budget
#print axioms Calculus.Schedule.deficit_sum_conserved
#print axioms Calculus.Schedule.skipped_activity_gains_deficit

-- Law V: Diversity-Constrained Greedy Selection
#print axioms Calculus.Select.pickBest_mem
#print axioms Calculus.Select.pickBest_optimal
#print axioms Calculus.Select.selectStep_eligible_spec
#print axioms Calculus.Select.selectBlock_length_le

-- Law VI: Adaptive Pace Hysteresis & Comparability
#print axioms Calculus.Pace.stepPace_pos
#print axioms Calculus.Pace.stepPace_accuracy_gated
#print axioms Calculus.Pace.stepPace_raise_bounded
#print axioms Calculus.Pace.stepPace_lower_bounded
#print axioms Calculus.Pace.stepPace_steady_band
#print axioms Calculus.Pace.sameBasis_refl
#print axioms Calculus.Pace.sameBasis_symm
#print axioms Calculus.Pace.sameBasis_trans
