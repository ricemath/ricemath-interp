*> Calls the finite-difference and weight functions of the C library directly (no wrapper):
*> fd_weights, fd_weights_all_orders, fd_stencil_uniform, derivative_sampled, noise_gain,
*> influence_weights_linear. Each result is checked against a value that follows from the formula;
*> each function also gets one invalid input and must answer with the error kind.
IDENTIFICATION DIVISION.
PROGRAM-ID. FD-TEST.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-status.cpy".
COPY "ricemath-structs.cpy".
01 RC        BINARY-LONG.
01 KIND      BINARY-LONG.
01 CHECKED   BINARY-LONG VALUE 0.
01 FAILS     BINARY-LONG VALUE 0.
01 I         BINARY-LONG.
01 NULLP     USAGE POINTER VALUE NULL.
01 N3        BINARY-DOUBLE UNSIGNED VALUE 3.
01 N5        BINARY-DOUBLE UNSIGNED VALUE 5.
01 N6        BINARY-DOUBLE UNSIGNED VALUE 6.
01 N1        BINARY-DOUBLE UNSIGNED VALUE 1.
01 N2        BINARY-DOUBLE UNSIGNED VALUE 2.
01 N0        BINARY-DOUBLE UNSIGNED VALUE 0.
01 CNT       BINARY-DOUBLE UNSIGNED.
01 K0        BINARY-LONG VALUE 0.
01 X0        COMP-2 VALUE 0.
01 XQ        COMP-2.
01 NODES     COMP-2 OCCURS 5.
01 XS        COMP-2 OCCURS 5.
01 YS        COMP-2 OCCURS 5.
01 OUT       COMP-2 OCCURS 12.
01 WORK      COMP-2 OCCURS 20.
01 GAIN      COMP-2.
01 WGT       COMP-2 OCCURS 3.
01 EXPECT    COMP-2.
01 DIFF      COMP-2.
PROCEDURE DIVISION.
MAIN.
    COMPUTE NODES(1) = -1
    MOVE 0 TO NODES(2)
    MOVE 1 TO NODES(3)
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5
        COMPUTE XS(I) = I - 1
        COMPUTE YS(I) = (I - 1) * (I - 1)
    END-PERFORM

    *> fd_weights: first derivative at 0 on -1, 0, 1 is -1/2, 0, 1/2.
    CALL "rm_interp_fd_weights" USING BY VALUE X0 BY REFERENCE NODES(1)
        BY VALUE N3 N1 BY REFERENCE OUT(1) BY VALUE N3 BY REFERENCE WORK(1)
        BY VALUE N6 BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-OK
    MOVE -0.5 TO EXPECT
    MOVE OUT(1) TO DIFF
    PERFORM CHECK-NEAR
    MOVE 0 TO EXPECT
    MOVE OUT(2) TO DIFF
    PERFORM CHECK-NEAR
    MOVE 0.5 TO EXPECT
    MOVE OUT(3) TO DIFF
    PERFORM CHECK-NEAR
    *> invalid: order 3 needs more than 3 nodes
    CALL "rm_interp_fd_weights" USING BY VALUE X0 BY REFERENCE NODES(1)
        BY VALUE N3 N3 BY REFERENCE OUT(1) BY VALUE N3 BY REFERENCE WORK(1)
        BY VALUE N6 BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-ERR

    *> noise_gain of -1/2, 0, 1/2 is sqrt(1/2).
    MOVE -0.5 TO WGT(1)
    MOVE 0 TO WGT(2)
    MOVE 0.5 TO WGT(3)
    CALL "rm_interp_noise_gain" USING BY REFERENCE WGT(1) BY VALUE N3
        BY REFERENCE GAIN RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-OK
    COMPUTE EXPECT = FUNCTION SQRT (0.5)
    MOVE GAIN TO DIFF
    PERFORM CHECK-NEAR
    CALL "rm_interp_noise_gain" USING BY VALUE NULLP N3
        BY REFERENCE GAIN RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-ERR

    *> fd_weights_all_orders: order 0 is 0, 1, 0; order 1 is -1/2, 0, 1/2 (max order 1: 6 values).
    CALL "rm_interp_fd_weights_all_orders" USING BY VALUE X0
        BY REFERENCE NODES(1) BY VALUE N3 N1 BY REFERENCE OUT(1) BY VALUE N6
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-OK
    MOVE 1 TO EXPECT
    MOVE OUT(2) TO DIFF
    PERFORM CHECK-NEAR
    MOVE 0.5 TO EXPECT
    MOVE OUT(6) TO DIFF
    PERFORM CHECK-NEAR
    CALL "rm_interp_fd_weights_all_orders" USING BY VALUE X0
        BY REFERENCE NODES(1) BY VALUE N3 N1 BY REFERENCE OUT(1) BY VALUE N2
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-ERR

    *> fd_stencil_uniform: central, first derivative, accuracy 2 -> 3 points -1/2, 0, 1/2.
    CALL "rm_interp_fd_stencil_uniform" USING BY VALUE N1 N2 K0
        BY REFERENCE OUT(1) BY VALUE N5 BY REFERENCE CNT
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-OK
    ADD 1 TO CHECKED
    IF CNT NOT = 3
        ADD 1 TO FAILS
        DISPLAY "fd: stencil count " CNT
    END-IF
    MOVE 0.5 TO EXPECT
    MOVE OUT(3) TO DIFF
    PERFORM CHECK-NEAR
    CALL "rm_interp_fd_stencil_uniform" USING BY VALUE N1 N0 K0
        BY REFERENCE OUT(1) BY VALUE N5 BY REFERENCE CNT
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-ERR

    *> derivative_sampled of y = x*x on 0..4, 3 points: 0, 2, 4, 6, 8 inside the data (exact for a quadratic).
    CALL "rm_interp_derivative_sampled" USING BY REFERENCE XS(1) BY VALUE N5
        BY REFERENCE YS(1) BY VALUE N5 N1 N3 BY REFERENCE OUT(1) BY VALUE N5
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-OK
    MOVE 4 TO EXPECT
    MOVE OUT(3) TO DIFF
    PERFORM CHECK-NEAR
    MOVE 8 TO EXPECT
    MOVE OUT(5) TO DIFF
    PERFORM CHECK-NEAR
    CALL "rm_interp_derivative_sampled" USING BY REFERENCE XS(1) BY VALUE N5
        BY REFERENCE YS(1) BY VALUE N3 N1 N3 BY REFERENCE OUT(1) BY VALUE N5
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-ERR

    *> influence_weights_linear at xq = 1.25 on 0..4: weights 0.75 and 0.25 at the knots 1 and 2.
    MOVE 1.25 TO XQ
    CALL "rm_interp_influence_weights_linear" USING BY REFERENCE XS(1)
        BY VALUE N5 XQ BY REFERENCE OUT(1) BY VALUE N5
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-OK
    MOVE 0.75 TO EXPECT
    MOVE OUT(2) TO DIFF
    PERFORM CHECK-NEAR
    MOVE 0.25 TO EXPECT
    MOVE OUT(3) TO DIFF
    PERFORM CHECK-NEAR
    MOVE 9 TO XQ
    CALL "rm_interp_influence_weights_linear" USING BY REFERENCE XS(1)
        BY VALUE N5 XQ BY REFERENCE OUT(1) BY VALUE N5
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    PERFORM CHECK-ERR

    DISPLAY "fd: " CHECKED " checks, " FAILS " failures"
    IF FAILS > 0 OR CHECKED < 20
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

CHECK-OK.
    ADD 1 TO CHECKED
    IF RC NOT = 0
        ADD 1 TO FAILS
        DISPLAY "fd: unexpected status " RC
    END-IF.

CHECK-ERR.
    ADD 1 TO CHECKED
    COMPUTE KIND = FUNCTION MOD (RC, 256)
    IF KIND = 0
        ADD 1 TO FAILS
        DISPLAY "fd: invalid input gave no error"
    END-IF.

*> DIFF holds the value, EXPECT the target; compare with 1e-12.
CHECK-NEAR.
    ADD 1 TO CHECKED
    COMPUTE DIFF = FUNCTION ABS (DIFF - EXPECT)
    IF DIFF > 0.000000000001
        ADD 1 TO FAILS
        DISPLAY "fd: value differs by " DIFF
    END-IF.
END PROGRAM FD-TEST.
