f='src/ricemath_extreme-gpd_mle.ads'
s=open(f).read()
a=s.index('   type Pair_Result')
b=s.index('   --  Maximizes sum')
s=s[:a]+s[b:]
c=s.index('   --  Maximizes the fixed-shape')
s=s[:c]+'   --  Left for a continuation row: Gpd_Profile_Log_Likelihood and\n   --  Gpd_Shape_Profile_Interval.\nend Ricemath_Extreme.Gpd_Mle;\n'
open(f,'w').write(s)
f='tests/gpd_mle_tests.adb'
s=open(f).read()
a=s.index('         --  Rust doc examples')
b=s.index('      end Run;')
s=s[:a]+'''         --  Error order of the fit: values below the threshold.
         declare
            B : constant G.Fit_Result :=
              G.Gpd_Fit_Mle ([1.0, 2.0, -1.0], 0.0);
         begin
            Assert
              (not B.Ok
               and then Message (B.Failure)
                        = "invalid input data: must be at least the threshold",
               "below threshold");
         end;
'''+s[b:]
open(f,'w').write(s)
