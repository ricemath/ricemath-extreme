--  Coverage: every C name in capi/include/ricemath_extreme.h must be a
--  function of the Ada folder ada/src. The test fails and names each
--  C base name that has no word of the same name in ada/src.
package Coverage_Tests with SPARK_Mode => Off is
   procedure Run;
end Coverage_Tests;
