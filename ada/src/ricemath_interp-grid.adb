with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Grid
  with SPARK_Mode => Off  --  Float comparisons are outside SPARK.
is

   package Ops is new Ricemath_Interp.Float_Ops (Real);

   Bad_Index : constant Check_Result :=
     (Ok  => False,
      Err =>
        (Kind      => Invalid_Input,
         II_Name   => To_Text ("index"),
         II_Reason => To_Text ("outside validated slice")));

   function Fail (E : Error) return Check_Result
   is (Ok => False, Err => E);

   function Check_Grid
     (Name : String; X : Vector; Min_Points : Natural) return Check_Result is
   begin
      if X'Length < Min_Points then
         return Fail ((Too_Few_Points, To_Text (Name), X'Length, Min_Points));
      end if;
      for I in 0 .. X'Length - 1 loop
         declare
            V : constant Real := X (X'First + I);
         begin
            if not Ops.Is_Finite (V) then
               return Fail ((Not_Finite, To_Text (Name), I));
            end if;
            --  Both points are finite here, so "<=" is the negation of ">".
            if I > 0 and then V <= X (X'First + I - 1) then
               return Fail ((Not_Increasing, To_Text (Name), I));
            end if;
         end;
      end loop;
      return (Ok => True);
   end Check_Grid;

   function Check_Values
     (Name : String; V : Vector; Len : Natural) return Check_Result is
   begin
      if V'Length /= Len then
         return Fail ((Length_Mismatch, To_Text (Name), Len, V'Length));
      end if;
      for I in 0 .. V'Length - 1 loop
         if not Ops.Is_Finite (V (V'First + I)) then
            return Fail ((Not_Finite, To_Text (Name), I));
         end if;
      end loop;
      return (Ok => True);
   end Check_Values;

   function Find_Interval (X : Vector; T : Real) return Natural is
      N      : constant Natural := X'Length;
      Lo, Hi : Natural;
   begin
      if N < 2 or else T < X (X'First) then
         return 0;
      end if;
      if T >= X (X'Last) then
         return N - 2;
      end if;
      Lo := 0;
      Hi := N - 1;
      while Hi - Lo > 1 loop
         declare
            Mid : constant Natural := Lo + (Hi - Lo) / 2;
         begin
            if X (X'First + Mid) <= T then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return Lo;
   end Find_Interval;

   function Check_Point (Name : String; T : Real) return Check_Result is
   begin
      if Ops.Is_Finite (T) then
         return (Ok => True);
      end if;
      return
        Fail ((Invalid_Input, To_Text (Name), To_Text ("must be finite")));
   end Check_Point;

   function Locate
     (Name : String; X : Vector; T : Real; Rule : Extrapolate)
      return Locate_Result
   is
      Point : constant Check_Result := Check_Point (Name, T);
   begin
      if not Point.Ok then
         return (Ok => False, Err => Point.Err);
      end if;
      if Rule = Error_Outside then
         if X'Length = 0 then
            return (Ok => False, Err => Bad_Index.Err);
         end if;
         if T < X (X'First) or else T > X (X'Last) then
            return (Ok => False, Err => (Kind => Outside_Grid));
         end if;
      end if;
      return (Ok => True, Index => Find_Interval (X, T));
   end Locate;

   procedure Get
     (Values : Vector;
      Index  : Natural;
      Value  : out Real;
      Result : out Check_Result) is
   begin
      if Index >= Values'Length then
         Value := 0.0;
         Result := Bad_Index;
      else
         Value := Values (Values'First + Index);
         Result := (Ok => True);
      end if;
   end Get;

   procedure Set
     (Values : in out Vector;
      Index  : Natural;
      Value  : Real;
      Result : out Check_Result) is
   begin
      if Index >= Values'Length then
         Result := Bad_Index;
      else
         Values (Values'First + Index) := Value;
         Result := (Ok => True);
      end if;
   end Set;

end Ricemath_Interp.Grid;
