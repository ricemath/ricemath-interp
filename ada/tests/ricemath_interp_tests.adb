with AUnit.Assertions; use AUnit.Assertions;
with Ada.Directories;
with Ada.Text_IO;
pragma Warnings
  (Off, "condition is always", Reason => "the tests compare constants");
with Ricemath_Interp;           use Ricemath_Interp;
with Ricemath_Interp.Constants;

package body Ricemath_Interp_Tests is

   package Float_C is new Ricemath_Interp.Constants (Float);
   package Long_C is new Ricemath_Interp.Constants (Long_Float);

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

end Ricemath_Interp_Tests;
