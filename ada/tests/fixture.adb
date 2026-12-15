with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture is

   function Column_Count (T : Table) return Natural
   is (Natural (T.Names.Length));

   function Row_Count (T : Table) return Natural
   is (if T.Names.Is_Empty then 0
       else Natural (T.Cells.Length) / Natural (T.Names.Length));

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Column_Count (T) loop
         if T.Names (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Cell (T : Table; Row : Positive; Col : Positive) return String
   is (T.Cells ((Row - 1) * Column_Count (T) + Col));

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   --  Add the tab-separated fields of Line to V. Give the number of fields.
   procedure Split (Line : String; V : in out String_Vectors.Vector;
                    Count : out Natural)
   is
      Start : Positive := Line'First;
   begin
      Count := 0;
      for I in Line'First .. Line'Last + 1 loop
         if I > Line'Last or else Line (I) = ASCII.HT then
            V.Append (Line (Start .. I - 1));
            Count := Count + 1;
            Start := I + 1;
         end if;
      end loop;
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Count  : Natural;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Line : constant String :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw (Raw'First .. Raw'Last - 1) else Raw);
         begin
            Number := Number + 1;
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               if Result.Names.Is_Empty then
                  Split (Line, Result.Names, Count);
               else
                  Split (Line, Result.Cells, Count);
                  if Count /= Column_Count (Result) then
                     Ada.Text_IO.Close (File);
                     raise Bad_Fixture with
                       Path & ":" & Image (Number) & ": row has "
                       & Image (Count) & " fields, expected "
                       & Image (Column_Count (Result));
                  end if;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Names.Is_Empty then
         raise Bad_Fixture with Path & ": no header line";
      end if;
      return Result;
   end Read;

   function From_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);

   function To_Float (Field : String; Present : out Boolean) return Long_Float
   is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      Present := Field /= "-";
      if not Present then
         return 0.0;
      elsif Lower = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Lower = "inf" or else Lower = "+inf" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Lower = "-inf" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      elsif Field'Length = 0 then
         raise Bad_Fixture with "empty number field";
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Bad_Fixture with "bad number field '" & Field & "'";
   end To_Float;

end Fixture;
