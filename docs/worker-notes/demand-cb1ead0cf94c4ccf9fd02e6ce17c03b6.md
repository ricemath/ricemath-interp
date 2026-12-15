Plan: add Ada child package Ricemath_Interp.Libm (sqrt, fma for Float and Long_Float, ported from libm 0.2.16, MIT),
generic Float_Ops (Float trait helpers), Fixture reader and Replay helper in ada/tests, and AUnit tests.
Test vectors come from a generator (Go math.FMA/Sqrt, correctly rounded, same bits as libm), not typed by hand.
