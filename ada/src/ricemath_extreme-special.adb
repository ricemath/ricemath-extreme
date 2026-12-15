with Ricemath_Extreme.Float_Helpers;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Special with SPARK_Mode => Off is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   --  The next two constants are copied by script from src/generated/consts.rs.
   Euler : constant Long_Float :=
     0.577_215_664_901_532_9;
   Zeta : constant array (1 .. 59) of Long_Float :=
     [
      1.644_934_066_848_226_4,
      1.202_056_903_159_594_2,
      1.082_323_233_711_138_1,
      1.036_927_755_143_37,
      1.017_343_061_984_449_2,
      1.008_349_277_381_923,
      1.004_077_356_197_944_4,
      1.002_008_392_826_082_1,
      1.000_994_575_127_818,
      1.000_494_188_604_119_4,
      1.000_246_086_553_308,
      1.000_122_713_347_578_5,
      1.000_061_248_135_058_8,
      1.000_030_588_236_307,
      1.000_015_282_259_408_6,
      1.000_007_637_197_637_9,
      1.000_003_817_293_265,
      1.000_001_908_212_716_5,
      1.000_000_953_962_033_8,
      1.000_000_476_932_986_9,
      1.000_000_238_450_502_7,
      1.000_000_119_219_926,
      1.000_000_059_608_189,
      1.000_000_029_803_503_4,
      1.000_000_014_901_554_9,
      1.000_000_007_450_711_8,
      1.000_000_003_725_334,
      1.000_000_001_862_659_8,
      1.000_000_000_931_327_5,
      1.000_000_000_465_662_8,
      1.000_000_000_232_831,
      1.000_000_000_116_415_5,
      1.000_000_000_058_207_7,
      1.000_000_000_029_103_8,
      1.000_000_000_014_552,
      1.000_000_000_007_276,
      1.000_000_000_003_638,
      1.000_000_000_001_819,
      1.000_000_000_000_909_5,
      1.000_000_000_000_454_7,
      1.000_000_000_000_227_4,
      1.000_000_000_000_113_7,
      1.000_000_000_000_056_8,
      1.000_000_000_000_028_4,
      1.000_000_000_000_014_2,
      1.000_000_000_000_007,
      1.000_000_000_000_003_6,
      1.000_000_000_000_001_8,
      1.000_000_000_000_000_9,
      1.000_000_000_000_000_4,
      1.000_000_000_000_000_2,
      1.000_000_000_000_000_2,
      1.0,
      1.0,
      1.0,
      1.0,
      1.0,
      1.0,
      1.0
     ];
   function Exprel (V : Real) return Real
   is (if V = 0.0 then 1.0 else M.Exp_M1 (V) / V);
   function Ln_Gamma_1p_Ratio (X : Real) return Real is
      Acc  : Real := 0.0;
      N    : Real := 61.0;
      Even : Boolean := True;
      C    : Real;
   begin
      for I in reverse Zeta'Range loop
         N := N - 1.0;
         C := Real (Zeta (I)) / N;
         Acc := Acc * X + (if Even then C else -C);
         Even := not Even;
      end loop;
      return -Real (Euler) + X * Acc;
   end Ln_Gamma_1p_Ratio;
   function Ln_Gamma_1p (X : Real) return Real
   is (if abs X <= Real (Series_Limit)
       then X * Ln_Gamma_1p_Ratio (X)
       else M.Ln_Gamma (1.0 + X));
   function Gamma_Variance_Ratio (Xi : Real) return Real is
      Acc   : Real := 0.0;
      N     : Real := 61.0;
      Two_N : Real := 2.0 ** 61;
   begin
      for I in reverse Zeta'Range loop
         N := N - 1.0;
         Two_N := Two_N * 0.5;
         Acc := Acc * Xi + Real (Zeta (I)) * ((Two_N - 2.0) / N);
      end loop;
      return Acc;
   end Gamma_Variance_Ratio;
end Ricemath_Extreme.Special;
