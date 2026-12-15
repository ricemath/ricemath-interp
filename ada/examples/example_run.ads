--  The example of docs/ada.md. The program example.adb and the test of the
--  document both call Run, so the code and the output stay the same.

package Example_Run is

   --  Send each line of the output to Put_Line.
   procedure Run (Put_Line : not null access procedure (S : String));

end Example_Run;
