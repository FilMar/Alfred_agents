---
tags: [core, alfred, command, status, pi]
sources: [conversation, spec.json@fc610af, review.json@fc610af, tools/alfred/src/command/verdict.rs, tools/alfred/src/command/runner.rs]
---

## Decision

A run is `done` only when the last assistant message of `agent_end` has `stopReason: stop`. `verdict()` decides it, and `follow()` calls it when pi exits with 0. Every other end is `error: <reason>`, on one line. The reason is the message of the provider when there is one. `stream()` prints a status that is not `done` on stderr.

`stop` with no text is still `done`. The messages go to hist in every case.

`debate.sh` writes the synthesis to a `.part` file. It renames the file only when the run succeeds, so a resume never takes a cut synthesis for a finished one.

## Why

**The exit code of pi says nothing about the model.** pi exits with 0 on a 429, on a missing model and on the output limit. The run then said `done` with an empty answer. This led to two wrong diagnoses in one day: a limit on parallel runs, then GLM itself.

**`stop` is the only good end.** 178 pi sessions hold five values: `stop`, `toolUse`, `length`, `error`, `aborted`. A value pi adds later is an error with its name, not a silent `done`.

**No text is not a failure.** A run that writes a file may say nothing. Nine real answers did so.

**No retry.** With the quota gone, a retry only wastes time.

**Known gap.** No test sees the line on stderr: that mutant survives. It was checked by hand. A model name that does not exist gives a 404 and costs no quota.

## Cross-references

- [core_alfred_command_runs_pi_as_a_child_in_bwrap](core_alfred_command_runs_pi_as_a_child_in_bwrap) — how pi runs and what the other statuses are
