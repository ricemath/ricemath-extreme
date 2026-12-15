import os
os.chdir("ada")
p = "src/ricemath_extreme-threshold.adb"
s = open(p).read()
a = s.index("   --  The log of x over the threshold t")
b = s.index("end Ricemath_Extreme.Threshold;")
s = s[:a].rstrip() + "\n" + s[b:]
for l in ["   function Log_Ratio (X, T : Real) return Real;\n",
          "   function Check_Rank (Data : Data_Array; K : Natural) return Result;\n",
          "   function Log_Gap (A, B : Real) return Real;\n",
          "   function Check_Sorted (Data : Data_Array) return Result;\n"]:
    s = s.replace(l, "")
a = s.index("   function Check_Sorted (Data : Data_Array) return Result is")
b = s.index("   function Check_Finite")
s = s[:a] + s[b:]
open(p, "w").write(s)
p = "src/ricemath_extreme-threshold.ads"
s = open(p).read()
a = s.index("   --  Hill estimator")
b = s.index("end Ricemath_Extreme.Threshold;")
s = s[:a] + s[b:]
open(p, "w").write(s)
p = "tests/threshold_tests.adb"
s = open(p).read()
a = s.index("         --  Given sorted data, the tail")
b = s.index("      end Estimator_Tests;")
s = s[:a] + s[b:]
s = s.replace("         Sorted : constant Th.Data_Array :=\n           [1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0];\n", "")
open(p, "w").write(s)
