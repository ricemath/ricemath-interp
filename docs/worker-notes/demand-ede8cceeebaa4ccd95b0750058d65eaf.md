I will reproduce the wide cubic interval failure before changing its arithmetic.
I will keep the caller's floating-point type and preserve existing error names.
I will add independent value and derivative checks for ordinary and extreme intervals.
I will leave fixtures and oracle sources unchanged and run focused tests and the project gate.
Enabled regression fails as expected (0.0 versus 0.5); added independent scaled-polynomial and error tests before the arithmetic repair.
