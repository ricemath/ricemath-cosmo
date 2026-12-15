--  Test code: the comparison rules of tests/common/report.rs and the replay checks.
package Replay_Rules is

   --  err <= bound (False for NaN).
   function Within (Err, Bound : Long_Float) return Boolean is (Err <= Bound);

   --  Equal bits: the same value, NaN equal to NaN, and -0.0 distinct from 0.0.
   function Same_Bits (A, B : Long_Float) return Boolean;

   --  Equal bits, or |Y - Want| <= K * Eps * Scale.
   function Close (Y, Want, K, Eps, Scale : Long_Float) return Boolean;

end Replay_Rules;
