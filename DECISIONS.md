# Decisions
- Core has no dependencies, clocks or UI, so it builds anywhere. The hand-written
  JSON module exists because no crates were available; swapping to serde is fine
  if the round-trip and migration tests keep passing.
- "A little help" groups phases instead of dropping steps.
- Unknown tasks get a question, never generic filler steps.
- Missed repeats skip forward; there is no overdue pile-up.
- A corrupt data file is an error, never replaced with empty data.
