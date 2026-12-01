I will fix the lint checker post-check findings without changing the task plan.
I will inspect the existing lint baseline and preserve the standard's checks.
I will run focused lint checks and the checker self-test, then tools/gate.sh.
Only task-related source and this required progress record will change.
The original self-test passed; raw Ruff reproduced 34 findings. Split policy checks and added annotations; now checking the reduced findings before updating the exact baseline.
