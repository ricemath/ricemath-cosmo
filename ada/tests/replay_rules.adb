with Ada.Unchecked_Conversion;

package body Replay_Rules is

   pragma Validity_Checks (Off);
   type Bits is mod 2 ** 64;
   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Bits);

   function Same_Bits (A, B : Long_Float) return Boolean is
     ((A /= A and then B /= B) or else To_Bits (A) = To_Bits (B));

   function Close (Y, Want, K, Eps, Scale : Long_Float) return Boolean is
   begin
      return Same_Bits (Y, Want) or else Within (abs (Y - Want), K * Eps * Scale);
   end Close;

end Replay_Rules;
