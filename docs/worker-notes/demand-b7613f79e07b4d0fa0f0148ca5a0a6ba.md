I will inspect the MATLAB binding and repository rules, then add the authorized documentation and package files.
I will begin with tests that fail while those files are absent, then implement the example and temporary package build.
I will verify the example text, package installation, README-only addition, and run tools/gate.sh.
The existing gate discovers every test_*.m automatically; Octave, mkoctfile, and all miss_hit tools are installed. I am checking package metadata rules and writing the two failing tests next.
