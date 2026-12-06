I will inspect the MATLAB binding and repository rules, then add the authorized documentation and package files.
I will begin with tests that fail while those files are absent, then implement the example and temporary package build.
I will verify the example text, package installation, README-only addition, and run tools/gate.sh.
The existing gate discovers every test_*.m automatically; Octave, mkoctfile, and all miss_hit tools are installed. I am checking package metadata rules and writing the two failing tests next.
Both new tests fail on the absent deliverables as intended. Octave tries to create its default package-list file while restoring a missing list, so I will isolate package commands in a child Octave process with temporary configuration as well as prefix/list paths.
Added the example, package metadata/builder and full API/build documentation. The package test now runs in a fresh Octave process with a temporary configuration directory; next I am resolving focused-test and lint findings before the full gate.
The example output was captured directly from Octave into the document. I fixed relative-path loss caused by Octave run() changing directory; documentation paths are absolute and the docs test evaluates the script without a directory change.
Focused tests pass, including a deliberate documentation output mismatch reporting line 1 and a real temporary-prefix pkg install/load/uninstall. New tests take about 1.35 seconds total; all MATLAB style, lint and metric checks pass. The full gate is running.
Strengthened package checks to cover every generated INDEX name, version/copyright metadata, both original licence files, missing MEX rejection, and rejection of output inside the checkout before any folder is created.
The strengthened package test and all miss_hit checks pass. A comparison against the starting merge confirms README changed by exactly the requested MATLAB/Octave bullet. Package/example/test sources total 212 lines, below the 400-line limit.
