--  Reader of the tab-separated fixture files of tests/fixtures/ (test code).
--  Lines that start with "#" are comments. The first other line holds the
--  column names. Every row must have as many fields as there are columns.

with Ada.Containers.Indefinite_Vectors;

package Fixture is

   --  Raised for a bad file. The message names the file and the line.
   Bad_Fixture : exception;

   type Table is private;

   function Read (Path : String) return Table;

   function Column_Count (T : Table) return Natural;
   function Row_Count (T : Table) return Natural;

   --  The index (from 1) of a column, or 0 when the name is absent.
   function Column (T : Table; Name : String) return Natural;

   function Cell (T : Table; Row : Positive; Col : Positive) return String
   with Pre => Row <= Row_Count (T) and then Col <= Column_Count (T);

   --  Read one number: "-" is absent. NaN, inf, +inf and -inf are accepted,
   --  in any letter case. An empty field is an error.
   function To_Float (Field : String; Present : out Boolean) return Long_Float;

private

   package String_Vectors is new Ada.Containers.Indefinite_Vectors
     (Positive, String);

   type Table is record
      Names : String_Vectors.Vector;
      Cells : String_Vectors.Vector;
   end record;

end Fixture;
