package Sampling_Example is
   --  Calls Put once for each line of output.
   procedure Run (Put : not null access procedure (Line : String));
end Sampling_Example;
