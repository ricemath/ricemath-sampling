with Ada.Text_IO;
with Sampling_Example;

procedure Run_Example is
   procedure Put (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Line);
   end Put;
begin
   Sampling_Example.Run (Put'Access);
end Run_Example;
