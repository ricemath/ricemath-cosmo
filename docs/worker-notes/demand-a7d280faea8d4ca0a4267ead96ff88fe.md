I inspected the repository plan and the existing row-cap rule.
I changed only the cap from 400 to 800; search found no AGENTS cap check in tools or tests.
I will run the project gate and record its result here.
The gate passed fixture, spec, rustdoc, format, clippy, lint and reached cargo tests; tests still run.
