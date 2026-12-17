*> Structs of ricemath_interp.h with the C layout (8-byte alignment written as FILLER).
*> Put each struct in WORKING-STORAGE with COPY ... REPLACING if you need more than one.
*> rm_interp_error_detail (208 bytes). Pass BY REFERENCE. Pass NULL (BY VALUE 0 SIZE IS 8) for none.
01 RM-INTERP-ERROR-DETAIL.
   05 RM-DETAIL-CODE            BINARY-LONG.
   05 RM-DETAIL-SET             BINARY-LONG UNSIGNED.
   05 RM-DETAIL-EXPECTED        BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-FOUND           BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-INDEX           BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-EXPECTED-VALUE  COMP-2.
   05 RM-DETAIL-FOUND-VALUE     COMP-2.
   05 RM-DETAIL-FIELD           PIC X(32).
   05 RM-DETAIL-REASON          PIC X(128).
*> rm_interp_curve (40 bytes): x, y, d, n, extrapolate.
01 RM-INTERP-CURVE.
   05 RM-CURVE-X                USAGE POINTER.
   05 RM-CURVE-Y                USAGE POINTER.
   05 RM-CURVE-D                USAGE POINTER.
   05 RM-CURVE-N                BINARY-DOUBLE UNSIGNED.
   05 RM-CURVE-EXTRAPOLATE      BINARY-LONG.
   05 FILLER                    BINARY-LONG.
*> rm_interp_grid2 (40 bytes): x, nx, y, ny, z.
01 RM-INTERP-GRID2.
   05 RM-GRID-X                 USAGE POINTER.
   05 RM-GRID-NX                BINARY-DOUBLE UNSIGNED.
   05 RM-GRID-Y                 USAGE POINTER.
   05 RM-GRID-NY                BINARY-DOUBLE UNSIGNED.
   05 RM-GRID-Z                 USAGE POINTER.
*> rm_interp_curve_f32 (40 bytes).
01 RM-INTERP-CURVE-F32.
   05 RM-CURVE32-X              USAGE POINTER.
   05 RM-CURVE32-Y              USAGE POINTER.
   05 RM-CURVE32-D              USAGE POINTER.
   05 RM-CURVE32-N              BINARY-DOUBLE UNSIGNED.
   05 RM-CURVE32-EXTRAPOLATE    BINARY-LONG.
   05 FILLER                    BINARY-LONG.
*> rm_interp_grid2_f32 (40 bytes).
01 RM-INTERP-GRID2-F32.
   05 RM-GRID32-X               USAGE POINTER.
   05 RM-GRID32-NX              BINARY-DOUBLE UNSIGNED.
   05 RM-GRID32-Y               USAGE POINTER.
   05 RM-GRID32-NY              BINARY-DOUBLE UNSIGNED.
   05 RM-GRID32-Z               USAGE POINTER.
*> rm_interp_end (24 bytes) and rm_interp_end_f32 (12 bytes) are listed for completeness.
*> COBOL cannot pass a struct BY VALUE, so the two cubic_spline_slopes functions are not callable.
01 RM-INTERP-END.
   05 RM-END-KIND               BINARY-LONG.
   05 FILLER                    BINARY-LONG.
   05 RM-END-LEFT               COMP-2.
   05 RM-END-RIGHT              COMP-2.
01 RM-INTERP-END-F32.
   05 RM-END32-KIND             BINARY-LONG.
   05 RM-END32-LEFT             COMP-1.
   05 RM-END32-RIGHT            COMP-1.
