I will check the seven MATLAB length helpers against existing wrappers and coverage rules.
I will add only missing language bindings, replay checks, and the required documentation.
I will regenerate the MATLAB gap list and run focused gate steps; the full gate is reserved for the factory.
Confirmed docs/matlab.md already excludes all seven helpers because the gateway owns the buffers; adding explicit coverage rows and a regression check.
The new Octave coverage test failed on missing exclusions as expected. mw-test cannot collect MATLAB tests, so focused checks use Octave directly; seven specific coverage reasons are now written and the gap list regenerated.
Focused validation passed: Octave coverage 1/1; MATLAB style, lint and metrics; generator --check; language checker and self-test; Node checker regression 7/7. MATLAB gaps are 7 -> 0 with no new names or changes to other language lists.
Finished: seven documented exclusions match existing MEX buffer ownership; full tools/gate.sh remains for the factory as instructed.
The export check found no built shared C library; building only ricemath-interp-capi offline with two jobs, then retrying that focused gate check.
Final verification: offline release C build and C export parity check passed. All focused checks are green; full gate is deferred to the factory. Work is complete.
