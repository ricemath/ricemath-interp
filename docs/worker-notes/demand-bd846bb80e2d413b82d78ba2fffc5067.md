I will inspect the spline indexing lint and its baseline entry.
I will preserve public signatures and the exact order of arithmetic operations.
I will remove the lint exception with a minimal checked access change.
I will run focused spline tests, lint validation, and the declared project gate.
The spline exception covers all dynamic slice accesses; existing grid helpers provide checked access and an error path without new shared code. Removed the exception first to expose the lint failures.
