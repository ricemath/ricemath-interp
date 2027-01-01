with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Command_Line;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with AUnit.Assertions; use AUnit.Assertions;
with Ada.Directories;
with Ada.Text_IO;
with Ada.Exceptions;
with Ada.Unchecked_Conversion;
with Fixture;
with Coverage_Check;
with Grid_Tests;
with Interfaces;
with Libm_Vectors;
with Ricemath_Interp.Libm;
pragma Warnings
  (Off, "condition is always", Reason => "the tests compare constants");
with Ricemath_Interp;           use Ricemath_Interp;

procedure Test_Runner is

   package Fx renames Fixture;

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   package Float_C is new Constants (Float);
   package Long_C is new Constants (Long_Float);

   --  Read the version of the Rust crate from Cargo.toml.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File,
         (if Ada.Directories.Exists ("../Cargo.toml")
          then "../Cargo.toml" else "../../Cargo.toml"));
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 11
              and then Line (Line'First .. Line'First + 9) = "version = "
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + 11 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   --  Given the C header, when the Ada sources are read, then no C function is missing.
   procedure Test_Coverage (F : in out Fixture) is
      pragma Unreferenced (F);
      Gone : constant String := Coverage_Check.Missing ("../capi/include/ricemath_interp.h", "src");
   begin
      Assert (Gone = "", "C functions that are not in ada/src: " & Gone);
      Assert
        (Coverage_Check.Missing_Text
           ("rm_interp_aaa_eval(); rm_interp_aaa_eval_f32(); " &
            "rm_interp_aaa_eval_ratio(); rm_interp_aaa_eval_i64();", "src") = "",
         "number forms of a covered plain function need their own task");
      Assert
        (Coverage_Check.Missing_Text ("rm_interp_aaa_eval_i64();", "src") =
           "aaa_eval_i64 ",
         "a form without its plain C declaration stays missing");
      Assert
        (Coverage_Check.Missing_Text
           ("rm_interp_absent(); rm_interp_absent_f32(); " &
            "rm_interp_absent_ratio(); rm_interp_absent_i64();", "src") =
           "absent absent_f32 absent_ratio absent_i64 ",
         "an uncovered plain function and all its forms stay missing");
   end Test_Coverage;

   procedure Check (E : Error; Want : String) is
   begin
      Assert (Message (E) = Want, "got '" & Message (E) & "', want '" & Want & "'");
   end Check;

   procedure Test_Messages (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Check ((Too_Few_Points, To_Text ("x"), 2, 4),
             "grid x has 2 points, needs at least 4");
      Check ((Not_Increasing, To_Text ("y"), 3),
             "grid y is not strictly increasing at index 3");
      Check ((Not_Finite, To_Text ("z"), 0), "z[0] is not finite");
      Check ((Length_Mismatch, To_Text ("d"), 5, 4),
             "d has length 4, expected 5");
      Check ((Buffer_Too_Short, To_Text ("work"), 9, 7),
             "work has length 7, needs at least 9");
      Check ((Invalid_Input, To_Text ("end"), To_Text ("not finite")),
             "invalid input end: not finite");
      Check ((Kind => Outside_Grid), "the point is outside the grid");
      Check ((Out_Of_Range, To_Text ("slopes")),
             "slopes is out of the range of the float type");
   end Test_Messages;

   procedure Test_Float (F : in out Fixture) is
      pragma Unreferenced (F);
      use Float_C;
   begin
      Assert (Zero = 0.0 and One = 1.0 and Two = 2.0 and Three = 3.0
              and Half = 0.5, "small constants");
      Assert (Epsilon = 2.0 ** (-23), "epsilon");
      Assert (Min_Positive = 2.0 ** (-126), "min positive");
      Assert (Max = (2.0 - 2.0 ** (-23)) * 2.0 ** 127, "max");
      Assert (Mantissa_Digits = 24, "mantissa digits");
   end Test_Float;

   procedure Test_Long_Float (F : in out Fixture) is
      pragma Unreferenced (F);
      use Long_C;
   begin
      Assert (Zero = 0.0 and One = 1.0 and Two = 2.0 and Three = 3.0
              and Half = 0.5, "small constants");
      Assert (Epsilon = 2.0 ** (-52), "epsilon");
      Assert (Min_Positive = 2.0 ** (-1022), "min positive");
      Assert (Max = Long_Float'Last, "max");
      Assert (Mantissa_Digits = 53, "mantissa digits");
   end Test_Long_Float;

   function Dir return String
   is (if Ada.Directories.Exists ("../tests/fixtures/MANIFEST")
       then "../tests/fixtures/" else "../../tests/fixtures/");

   procedure Rows (Name : String; Want : Natural) is
      T : constant Fx.Table := Fx.Read (Dir & Name);
   begin
      Assert (Fx.Row_Count (T) = Want,
              Name & ": rows" & Natural'Image (Fx.Row_Count (T)));
      Assert (Fx.Column (T, "item") = 1 and Fx.Column (T, "k") > 0,
              Name & ": columns");
   end Rows;

   --  The row counts of the fixture files, as the Go reader gives them.
   procedure Test_Rows (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Rows ("grid2d.tsv", 280);
      Rows ("grid2d_f32.tsv", 280);
      Rows ("integrals.tsv", 624);
      Rows ("integrals_f32.tsv", 540);
      Rows ("points.tsv", 1939);
      Rows ("points_f32.tsv", 1939);
      Rows ("slopes.tsv", 135);
      Rows ("slopes_f32.tsv", 135);
   end Test_Rows;

   procedure Test_Bad_Row (F : in out Fixture) is
      pragma Unreferenced (F);
      File   : Ada.Text_IO.File_Type;
      Name   : constant String := "bad_fixture.tsv";
      Raised : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Name);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            T : constant Fx.Table := Fx.Read (Name);
         begin
            Assert (Fx.Row_Count (T) = 0, "bad row was read");
         end;
      exception
         when E : Fx.Bad_Fixture =>
            Raised := True;
            Assert (Ada.Exceptions.Exception_Message (E)
                    = Name & ":4: row has 1 fields, expected 2",
                    Ada.Exceptions.Exception_Message (E));
      end;
      Assert (Raised, "no error for a bad row");
      Ada.Directories.Delete_File (Name);
   end Test_Bad_Row;

   procedure Test_Floats (F : in out Fixture) is
      pragma Unreferenced (F);
      P : Boolean;
      V : Long_Float;
   begin
      V := Fx.To_Float ("-", P);
      Assert (not P and V = V, "dash");
      V := Fx.To_Float ("NaN", P);
      Assert (P and V /= V, "nan");
      V := Fx.To_Float ("-inf", P);
      Assert (P and V < -Long_Float'Last, "-inf");
      V := Fx.To_Float ("1.5e3", P);
      Assert (P and V = 1500.0, "number");
   end Test_Floats;

   function F64 is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function F32 is new Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function B64 is new Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function B32 is new Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_32;

   function U32 (V : Interfaces.Unsigned_64) return Interfaces.Unsigned_32
   is (Interfaces.Unsigned_32 (V));

   procedure Test_Libm (F : in out Fixture) is
      pragma Unreferenced (F);
      use Libm_Vectors;
      package L renames Ricemath_Interp.Libm;
   begin
      for I in Fma_Bits'Range (1) loop
         Assert (B64 (L.Fma (F64 (Fma_Bits (I, 1)), F64 (Fma_Bits (I, 2)),
                             F64 (Fma_Bits (I, 3)))) = Fma_Bits (I, 4),
                 "fma row" & Integer'Image (I));
         Assert (B32 (L.Fmaf (F32 (U32 (Fmaf_Bits (I, 1))),
                              F32 (U32 (Fmaf_Bits (I, 2))),
                              F32 (U32 (Fmaf_Bits (I, 3)))))
                 = U32 (Fmaf_Bits (I, 4)), "fmaf row" & Integer'Image (I));
         Assert (B64 (L.Sqrt (F64 (Sqrt_Bits (I, 1)))) = Sqrt_Bits (I, 2),
                 "sqrt row" & Integer'Image (I));
         Assert (B32 (L.Sqrtf (F32 (U32 (Sqrt_Bits (I, 3)))))
                 = U32 (Sqrt_Bits (I, 4)), "sqrtf row" & Integer'Image (I));
      end loop;
   end Test_Libm;

   package Grid_F32 is new Grid_Tests (Float);
   package Grid_F64 is new Grid_Tests (Long_Float);

   procedure Test_Grid_F32 (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Grid_F32.Check_Order;
      Grid_F32.Interval_Rule;
      Grid_F32.Outside_Rule;
      Grid_F32.Checked_Access;
      Grid_F32.Check_Interpolation;
      Grid_F32.Check_Pchip;
      Grid_F32.Check_Spline;
   end Test_Grid_F32;

   procedure Test_Grid_F64 (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Grid_F64.Check_Order;
      Grid_F64.Interval_Rule;
      Grid_F64.Outside_Rule;
      Grid_F64.Checked_Access;
      Grid_F64.Check_Interpolation;
      Grid_F64.Check_Pchip;
      Grid_F64.Check_Spline;
   end Test_Grid_F64;

   --  Given bicubic fixtures, replay all rows and Rust properties in each type.
   procedure Test_Bicubic_F32 (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Grid_F32.Check_Bicubic;
      Grid_F32.Check_Splines;
      Grid_F32.Check_Rational;
      Grid_F32.Check_Aaa;
      Grid_F32.Check_Batch;
      Grid_F32.Check_Ndgrid;
      Grid_F32.Check_Uncertain;
   end Test_Bicubic_F32;

   procedure Test_Bicubic_F64 (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Grid_F64.Check_Bicubic;
      Grid_F64.Check_Splines;
      Grid_F64.Check_Rational;
      Grid_F64.Check_Aaa;
      Grid_F64.Check_Batch;
      Grid_F64.Check_Ndgrid;
      Grid_F64.Check_Uncertain;
   end Test_Bicubic_F64;

   --  Replay of the linear rows: 195 rows, 27 of them error rows.
   procedure Test_Grid_Replay (F : in out Fixture) is
      pragma Unreferenced (F);
      Rows, Errors : Natural;
   begin
      Grid_F64.Replay (Dir & "points.tsv", Rows, Errors);
      Assert (Rows = 195 and Errors > 0, "f64 rows" & Natural'Image (Rows));
      Grid_F32.Replay (Dir & "points_f32.tsv", Rows, Errors);
      Assert (Rows = 195 and Errors > 0, "f32 rows" & Natural'Image (Rows));
   end Test_Grid_Replay;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version equals Cargo.toml",
                                 Test_Version'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Each C function is in ada/src or has a reason",
                                 Test_Coverage'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Error texts equal the Rust Display text",
                                 Test_Messages'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Constants for Float",
                                 Test_Float'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Constants for Long_Float",
                                 Test_Long_Float'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Fixture row counts equal the Go reader",
                                 Test_Rows'Unrestricted_Access));
      S.Add_Test (Caller.Create ("A bad row names the line",
                                 Test_Bad_Row'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Fixture numbers",
                                 Test_Floats'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Libm ports give the reference bits",
                                 Test_Libm'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Grid unit tests for Float",
                                 Test_Grid_F32'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Grid unit tests for Long_Float",
                                 Test_Grid_F64'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Grid fixture replay in f64 and f32",
                                 Test_Grid_Replay'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Bicubic fixtures and Rust properties for Float",
                                 Test_Bicubic_F32'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Bicubic fixtures and Rust properties for Long_Float",
                                 Test_Bicubic_F64'Unrestricted_Access));
      return S;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   --  A failed or crashed test sets a non-zero exit status, so the gate fails.
   case Runner (Reporter) is
      when AUnit.Success =>
         Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Success);
      when AUnit.Failure =>
         Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end case;
end Test_Runner;
