I will inspect the nine listed test files and the lint baseline against the repository rules.
I will remove the listed lint exceptions with behavior and arithmetic unchanged.
I will run focused lint/tests, then the declared project gate, and record the results.
Initial clippy passed with exceptions; removing them exposed unused shared routes and the owned column array. Added shared route coverage and borrowed columns; next run focused tests and lint.
