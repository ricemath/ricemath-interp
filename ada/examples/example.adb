with Ada.Text_IO;
with Example_Run;

procedure Example is
   procedure Write (S : String) is
   begin
      Ada.Text_IO.Put_Line (S);
   end Write;
begin
   Example_Run.Run (Write'Access);
end Example;
