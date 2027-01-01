--  Coverage test (test code): each function of the C header is in the Ada
--  sources, under the same name or under a listed other name, or it has a reason.
package Coverage_Check is
   --  Read the C header and ada/src/*.ads. Missing gets the C names that are
   --  not covered, separated by spaces; it is empty when all is covered.
   --  Header and Src_Dir are paths. The header is read in place.
   function Missing (Header, Src_Dir : String) return String;
   --  Check a header supplied as text, including synthetic coverage regressions.
   function Missing_Text (Header_Text, Src_Dir : String) return String;
end Coverage_Check;
