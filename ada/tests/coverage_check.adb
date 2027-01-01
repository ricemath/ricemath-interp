with Ada.Characters.Handling;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Coverage_Check is

   type Name_Access is access constant String;
   type Entry_Type is record
      Kind   : Character;
      C_Name : Name_Access;
      File   : Name_Access;  --  the child package, for example "bspline"; "" for any
      Ada    : Name_Access;  --  the Ada subprogram, or the reason for Kind 'R'
   end record;

   function N (S : String) return Name_Access is (new String'(S));

   --  Kind 'M': the function has another name in Ada. Kind 'O': the function is an
   --  option of another Ada function (the uncertain query point is 0). Kind 'R':
   --  Ada has no such function; the text is the reason (also named on docs/ada.md).
   Table : constant array (Positive range <>) of Entry_Type :=
     [('M', N ("aaa_eval"), N ("aaa"), N ("eval")),
      ('M', N ("aaa_fit"), N ("aaa"), N ("fit")),
      ('M', N ("aaa_work_len"), N ("aaa"), N ("work_len")),
      ('M', N ("bspline_basis"), N ("bspline"), N ("basis")),
      ('M', N ("bspline_basis_derivs"), N ("bspline"), N ("basis_derivs")),
      ('M', N ("bspline_derivative"), N ("bspline"), N ("derivative")),
      ('M', N ("bspline_insert_knot"), N ("bspline"), N ("insert_knot")),
      ('M', N ("bspline_integral"), N ("bspline"), N ("integral")),
      ('M', N ("bspline_interpolate"), N ("bspline"), N ("interpolate")),
      ('M', N ("bspline_interpolate_end"), N ("bspline"), N ("interpolate_end")),
      ('M', N ("bspline_interpolate_knots"), N ("bspline"), N ("interpolate_knots")),
      ('M', N ("bspline_least_squares"), N ("bspline"), N ("least_squares")),
      ('M', N ("bspline_value"), N ("bspline"), N ("value_at")),
      ('M', N ("bspline_work_len"), N ("bspline"), N ("work_len")),
      ('M', N ("cubic_eval"), N ("cubic"), N ("eval")),
      ('M', N ("cubic_integral"), N ("cubic"), N ("integral")),
      ('M', N ("smoothing_spline_gcv"), N ("smoothing"), N ("fit_gcv")),
      ('M', N ("smoothing_spline_lambda"), N ("smoothing"), N ("fit_lambda")),
      ('M', N ("smoothing_spline_sse"), N ("smoothing"), N ("fit_sse")),
      ('M', N ("smoothing_spline_work_len"), N ("smoothing"), N ("work_len")),
      ('O', N ("akima_u"), N ("uncertain"), N ("akima_u_xq")),
      ('O', N ("cubic_u"), N ("uncertain"), N ("cubic_u_xq")),
      ('O', N ("linear_u"), N ("uncertain"), N ("linear_u_xq")),
      ('O', N ("pchip_u"), N ("uncertain"), N ("pchip_u_xq")),
      ('R', N ("version"), N (""), N ("the constant Ricemath_Interp.Version")),
      ('R', N ("status_name"), N (""), N ("an Ada error is a value; Message gives the text")),
      ('R', N ("error_kind"), N (""), N ("the Error record holds the kind")),
      ('R', N ("error_kind_name"), N (""), N ("Error_Kind'Image gives the name")),
      ('R', N ("linear_eval"), N (""), N ("no 1-D linear package; Bilinear and Grid.Locate give the method")),
      ('R', N ("linear_integral"), N (""), N ("no 1-D linear package; Bilinear and Grid.Locate give the method")),
      ('M', N ("linear_values_sorted"), N ("batch"), N ("linear_values_sorted")),
      ('M', N ("cubic_values_sorted"), N ("batch"), N ("cubic_values_sorted"))];

   Form_Suffixes : constant array (Positive range <>) of Name_Access :=
     [N ("_f32"), N ("_ratio"), N ("_i64")];

   function Lower (S : String) return String
   is (Ada.Characters.Handling.To_Lower (S));

   function Read_File (Path : String) return String is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Text);
   end Read_File;

   function Is_Ident (C : Character) return Boolean
   is (C in 'a' .. 'z' | '0' .. '9' | '_');

   --  True when "procedure Name" or "function Name" is in Text (lower case).
   function Declares (Text, Name : String) return Boolean is
   begin
      for Word in 1 .. 2 loop
         declare
            Key : constant String := (if Word = 1 then "procedure " else "function ") & Name;
         begin
            for I in Text'First .. Text'Last - Key'Length + 1 loop
               if Text (I .. I + Key'Length - 1) = Key
                 and then (I + Key'Length > Text'Last
                           or else not Is_Ident (Text (I + Key'Length)))
                 and then (I = Text'First or else Text (I - 1) = ' ' or else Text (I - 1) = ASCII.LF)
               then
                  return True;
               end if;
            end loop;
         end;
      end loop;
      return False;
   end Declares;

   function Missing (Header, Src_Dir : String) return String
   is (Missing_Text (Read_File (Header), Src_Dir));

   function Missing_Text (Header_Text, Src_Dir : String) return String is
      H      : constant String := Header_Text;
      Prefix : constant String := "rm_interp_";
      All_Src, Result : Unbounded_String;
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      I      : Positive := H'First;
      Seen   : Unbounded_String;
   begin
      Ada.Directories.Start_Search (Search, Src_Dir, "ricemath_interp*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         Append (All_Src, "@@" & Ada.Directories.Simple_Name (Item) & ASCII.LF);
         Append (All_Src, Lower (Read_File (Ada.Directories.Full_Name (Item))));
      end loop;
      Ada.Directories.End_Search (Search);
      declare
         Src : constant String := To_String (All_Src);

         --  The text of one child package file, or all the text when File is "".
         function Text_Of (File : String) return String is
            Key : constant String := "@@ricemath_interp-" & File & ".ads";
         begin
            if File = "" then
               return Src;
            end if;
            for P in Src'First .. Src'Last - Key'Length + 1 loop
               if Src (P .. P + Key'Length - 1) = Key then
                  declare
                     Q : Natural := P + Key'Length;
                  begin
                     while Q < Src'Last and then Src (Q .. Q + 1) /= "@@" loop
                        Q := Q + 1;
                     end loop;
                     return Src (P .. Q);
                  end;
               end if;
            end loop;
            return "";
         end Text_Of;

         function Plain_Covered (Name : String) return Boolean is
         begin
            for E of Table loop
               if E.C_Name.all = Name then
                  return
                    (if E.Kind = 'R'
                     then True
                     else Declares (Text_Of (E.File.all), E.Ada.all));
               end if;
            end loop;
            return Declares (Src, Name);
         end Plain_Covered;

         function Covered (Name : String) return Boolean is
         begin
            --  The number forms of this language come with their own task.
            for Suffix of Form_Suffixes loop
               if Name'Length > Suffix'Length
                 and then Name (Name'Last - Suffix'Length + 1 .. Name'Last) = Suffix.all
               then
                  declare
                     Plain : constant String := Name (Name'First .. Name'Last - Suffix'Length);
                  begin
                     return Ada.Strings.Fixed.Index (H, Prefix & Plain & "(") /= 0 and then Plain_Covered (Plain);
                  end;
               end if;
            end loop;
            return Plain_Covered (Name);
         end Covered;
      begin
         while I <= H'Last - Prefix'Length loop
            if H (I .. I + Prefix'Length - 1) = Prefix then
               declare
                  First : constant Positive := I + Prefix'Length;
                  Last  : Natural := First;
               begin
                  while Last <= H'Last and then Is_Ident (H (Last)) loop
                     Last := Last + 1;
                  end loop;
                  if Last <= H'Last and then H (Last) = '(' and then Last > First then
                     declare
                        Name : constant String := H (First .. Last - 1);
                     begin
                        if Index (Seen, " " & Name & " ") = 0
                        then
                           Append (Seen, " " & Name & " ");
                           if not Covered (Name) then
                              Append (Result, Name & " ");
                           end if;
                        end if;
                     end;
                  end if;
                  I := Last;
               end;
            else
               I := I + 1;
            end if;
         end loop;
      end;
      return To_String (Result);
   end Missing_Text;
end Coverage_Check;
