package body Ricemath_Interp
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      R : Text;
   begin
      R.Length := S'Length;
      R.Data (1 .. S'Length) := S;
      return R;
   end To_Text;

   function Image (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end Image;

   function Count_Image (N : Natural) return String
   with Post => Count_Image'Result'Length >= 1;

   function Count_Image (N : Natural) return String is
      Raw : constant String := Natural'Image (N);
   begin
      return Raw (Raw'First + 1 .. Raw'Last);
   end Count_Image;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Too_Few_Points   =>
            return
              "grid "
              & Image (E.TF_Name)
              & " has "
              & Count_Image (E.TF_Count)
              & " points, needs at least "
              & Count_Image (E.TF_Needed);

         when Not_Increasing   =>
            return
              "grid "
              & Image (E.NI_Name)
              & " is not strictly increasing at index "
              & Count_Image (E.NI_Index);

         when Not_Finite       =>
            return
              Image (E.NI_Name)
              & "["
              & Count_Image (E.NI_Index)
              & "] is not finite";

         when Length_Mismatch  =>
            return
              Image (E.LM_Name)
              & " has length "
              & Count_Image (E.LM_Got)
              & ", expected "
              & Count_Image (E.LM_Expected);

         when Buffer_Too_Short =>
            return
              Image (E.BS_Name)
              & " has length "
              & Count_Image (E.BS_Got)
              & ", needs at least "
              & Count_Image (E.BS_Needed);

         when Invalid_Input    =>
            return
              "invalid input "
              & Image (E.II_Name)
              & ": "
              & Image (E.II_Reason);

         when Outside_Grid     =>
            return "the point is outside the grid";

         when Duplicate_Points =>
            return
              "points "
              & Count_Image (E.DP_First)
              & " and "
              & Count_Image (E.DP_Second)
              & " are equal";

         when Ill_Conditioned  =>
            return
              "the system is ill-conditioned (condition estimate about 1e"
              & Long_Long_Integer'Image (E.IC_Log10)
              & ")";

         when Out_Of_Range     =>
            return
              Image (E.OR_Name) & " is out of the range of the float type";
      end case;
   end Message;

end Ricemath_Interp;
