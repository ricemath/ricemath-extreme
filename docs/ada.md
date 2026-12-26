# Ada library `ricemath_extreme`

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#vb)

A native Ada 2022 port of the Rust crate, in the folder `ada/`. It works with `Float` and `Long_Float`. Each function gives a `Result`: a value, or an error that says what is wrong.

**The C library.** The calls of `Ricemath_Extreme.Gev`, `Ricemath_Extreme.Gpd`, `Ricemath_Extreme.Float_Gev`, `Ricemath_Extreme.Float_Gpd`, `Ricemath_Extreme.Long_Float_Gev`, `Ricemath_Extreme.Long_Float_Gpd`, `Ricemath_Extreme.Moments`, `Ricemath_Extreme.Return_Level` and `Ricemath_Extreme.Threshold` need the C library (`libricemath_extreme_capi`). The package `Ricemath_Extreme.C_Uncertain` imports 50 C functions, and `Ricemath_Extreme.Measured_Support` uses them. A program that uses one of these packages needs the C library, even when it makes only a plain call, because the package body imports it. The other packages, such as `Ricemath_Extreme.Likelihood`, `Ricemath_Extreme.Sample` and `Ricemath_Extreme.Special`, are native Ada. Link the C library with this line (the same one that `ada/gate.sh` uses in the project gate):

```sh
gnatmake -Iada/src main.adb -largs target/release/libricemath_extreme_capi.a -ldl -lpthread -lm
```

## Install

The crate is not in the Alire index yet, so you cannot add it by name alone. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-extreme
cd <your project>
alr with ricemath_extreme --use=<path of the copy>/ada
```

The crate name is the `name` in `ada/alire.toml`. When all Ada libraries are in one crate named `ricemath` in the index, `alr with` will install it without `--use`.

You can also use the project file with `gprbuild`.

From a clone of the repository: add `with "ada/ricemath_extreme.gpr";` to your project file.

## Use

Pick one instance: `Ricemath_Extreme.Long_Float_Gev` (also `Float_Gev`, `Long_Float_Gpd`, `Long_Float_Gpd_Mle`, `Long_Float_Likelihood`). Call a function. Test `Result.Ok`. If it is false, `Result.Failure` holds the error and `Ricemath_Extreme.Message` gives its text. Parameters are `Loc`, `Scale` and `Shape`. Scale must be above 0. A `Float` instance and a `Long_Float` instance give the same answers within the type precision.

## Example

```ada
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Extreme;
with Ricemath_Extreme.Long_Float_Gev;

--  Example of the user page docs/ada.md. A test keeps both equal.

procedure Example is
   use type Ricemath_Extreme.Status_Kind;
   package Gev renames Ricemath_Extreme.Long_Float_Gev;
   Density : constant Gev.Types.Result :=
     Gev.Gev_Pdf (-3.0, 0.0, 1.0, -2.0);
   Failure : constant Gev.Types.Result :=
     Gev.Gev_Ln_Pdf (0.5, 0.0, 1.0, -2.0);
begin
   if Density.Ok then
      Ada.Text_IO.Put ("gev_pdf = ");
      Ada.Long_Float_Text_IO.Put
        (Density.Value, Fore => 1, Aft => 10, Exp => 0);
      Ada.Text_IO.New_Line;
   end if;
   if not Failure.Ok then
      Ada.Text_IO.Put_Line
        (Boolean'Image (Failure.Failure.Kind = Ricemath_Extreme.No_Value));
      Ada.Text_IO.Put_Line (Ricemath_Extreme.Message (Failure.Failure));
   end if;
end Example;
```

Output:

```text
gev_pdf = 0.0268173454
TRUE
no value: x is outside the support: the density is 0
```

## Units and errors

Every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1. A function gives a `Result`, or a `Moments_Result`, `Fit_Result`, `Derivative_Result` or `Count_Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised. Each section below gives the call, units, errors and an example. A section that says "as above" uses this text.

## Functions

### Gev_Pdf
**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve. Call: `function Gev_Pdf (X, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gev_Pdf (-3.0, 0.0, 1.0, -2.0)`.

### Gev_Ln_Pdf
**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values. Call: `function Gev_Ln_Pdf (X, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. `No_Value` outside the support. Example: `Gev.Gev_Ln_Pdf (0.5, 0.0, 1.0, -2.0)`.

### Gev_Cdf
**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is. Call: `function Gev_Cdf (X, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gev_Cdf (1.0, 0.0, 1.0, 0.1)`.

### Gev_Sf
**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level. Call: `function Gev_Sf (X, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gev_Sf (1.0, 0.0, 1.0, 0.1)`.

### Gev_Quantile
**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level. Call: `function Gev_Quantile (P, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. P is between 0 and 1. Example: `Gev.Gev_Quantile (0.9, 0.0, 1.0, 0.1)`.

### Gpd_Pdf
**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve. Call: `function Gpd_Pdf (X, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gpd_Pdf (1.0, 0.0, 1.0, 0.1)`.

### Gpd_Ln_Pdf
**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values. Call: `function Gpd_Ln_Pdf (X, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gpd_Ln_Pdf (1.0, 0.0, 1.0, 0.1)`.

### Gpd_Cdf
**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is. Call: `function Gpd_Cdf (X, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gpd_Cdf (1.0, 0.0, 1.0, 0.1)`.

### Gpd_Sf
**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is. Call: `function Gpd_Sf (X, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gpd_Sf (1.0, 0.0, 1.0, 0.1)`.

### Gpd_Quantile
**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level. Call: `function Gpd_Quantile (P, Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gpd_Quantile (0.9, 0.0, 1.0, 0.1)`.

### Gev_Mean
**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average. Call: `function Gev_Mean (Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gev_Mean (0.0, 1.0, 0.1)`.

### Gev_Variance
**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year. Call: `function Gev_Variance (Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gev_Variance (0.0, 1.0, 0.1)`.

### Gpd_Mean
**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold. Call: `function Gpd_Mean (Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gpd_Mean (0.0, 1.0, 0.1)`.

### Gpd_Variance
**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other. Call: `function Gpd_Variance (Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Gev.Gpd_Variance (0.0, 1.0, 0.1)`.

### Sample_L_Moments
**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve. Call: `function Sample_L_Moments (Data : Data_Array) return Moments_Result`. Data is in the units of your data. `Invalid_Input` for bad data. Example: `Gev.Sample_L_Moments (Data)`.

### Gev_Fit_Mle
**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit. Call: `function Gev_Fit_Mle (Data : Real_Array) return Fit_Result`. Data may be in any order and is in the units of your data. Errors: `Invalid_Input`, `No_Value` or `No_Convergence`. Example: `Gev_Mle.Gev_Fit_Mle (Data)`.

### Gev_Fit_Pwm
**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples. Call: `function Gev_Fit_Pwm (Data : Data_Array) return Fit_Result`. Data must be in ascending order. Errors: `Invalid_Input`, `No_Value` or `No_Convergence`. Example: `Pwm_Fit.Gev_Fit_Pwm (Data)`.

### Gpd_Fit_Pwm
**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable. Call: `function Gpd_Fit_Pwm (Data : Data_Array; Threshold : Real) return Fit_Result`. Data must be in ascending order. Errors: `Invalid_Input`, `No_Value` or `No_Convergence`. Example: `Pwm_Fit.Gpd_Fit_Pwm (Data, Threshold)`.

### Gpd_Fit_Mle
**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold. Call: `function Gpd_Fit_Mle (Data : Real_Array; Threshold : Real) return Fit_Result`. Data and Threshold are in the units of your data. Errors: `Invalid_Input`, `No_Value` or `No_Convergence`. Example: `Gpd_Mle.Gpd_Fit_Mle (Data, Threshold)`.

### Gev_Log_Likelihood
**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit. Call: `function Gev_Log_Likelihood (Data : Real_Array; Loc, Scale, Shape : Real) return Types.Result`. Units and errors: as above. `No_Value` if a value is outside the support. Example: `Likelihood.Gev_Log_Likelihood (Data, Loc, Scale, Shape)`.

### Gpd_Log_Likelihood
**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit. Call: `function Gpd_Log_Likelihood (Data : Real_Array; Threshold, Scale, Shape : Real) return Types.Result`. Units and errors: as above. Example: `Likelihood.Gpd_Log_Likelihood (Data, Threshold, Scale, Shape)`.

### Gev_Return_Level
**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood". Call: `function Gev_Return_Level (Period, Loc, Scale, Shape : Real) return Types.Result`. Period is in blocks. Errors: as above. Example: `Gev.Gev_Return_Level (100.0, 0.0, 1.0, 0.1)`.

### Gpd_Return_Level
**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold. Call: `function Gpd_Return_Level (Period, Rate, Threshold, Scale, Shape : Real) return Types.Result`. Period is in observations. Errors: as above. Example: `Gev.Gpd_Return_Level (100.0, 0.1, 10.0, 1.0, 0.1)`.

### Mean_Excess
**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts. Call: `function Mean_Excess (Data : Data_Array; Threshold : Real) return Types.Result`. Data and Threshold are in the units of your data. `Invalid_Input` for bad data or threshold. Example: `Threshold.Mean_Excess (Data, 10.0)`.

### Gpd_Mean_Excess
**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit. Call: `function Gpd_Mean_Excess (Level, Threshold, Scale, Shape : Real) return Types.Result`. Level and Threshold are in the units of your data. `Invalid_Input` for a level below the threshold; `No_Value` if the shape is 1 or more. Example: `Threshold.Gpd_Mean_Excess (12.0, 10.0, 1.0, 0.1)`.

### Gev_R_Largest_Log_Likelihood
Scores how well a GEV curve fits the r largest values of each block. Call: `function Gev_R_Largest_Log_Likelihood (Data : Real_Array; R : Natural; Loc, Scale, Shape : Real) return Types.Result`. R counts the values kept for each block. `Invalid_Input` for a bad R or parameter; `No_Value` outside the support. Example: `Likelihood.Gev_R_Largest_Log_Likelihood (Data, 2, Loc, Scale, Shape)`.

### Point_Process_Log_Likelihood
Scores how well a point-process model fits the values above a threshold. Call: `function Point_Process_Log_Likelihood (Data : Real_Array; Threshold, Blocks, Loc, Scale, Shape : Real) return Types.Result`. Blocks is the number of blocks. Empty data is valid. Errors as for the GEV likelihood. Example: `Likelihood.Point_Process_Log_Likelihood (Data, Threshold, Blocks, Loc, Scale, Shape)`.

### Gev_Score
Gives the slope of the GEV log-likelihood for Loc, Scale and Shape. Call: `function Gev_Score (Data : Real_Array; Loc, Scale, Shape : Real) return Derivative_Result`. The three values are per unit of each parameter. `Invalid_Input` or `No_Value`. Example: `Likelihood.Gev_Score (Data, Loc, Scale, Shape)`.

### Gev_Observed_Information
Gives the negative second derivatives of the GEV log-likelihood, for standard errors. Call: `function Gev_Observed_Information (Data : Real_Array; Loc, Scale, Shape : Real) return Derivative_Result`. Nine values in row order: Loc, Scale, Shape. Errors as for `Gev_Score`. Example: `Likelihood.Gev_Observed_Information (Data, Loc, Scale, Shape)`.

### Gpd_Score
Gives the slope of the GPD log-likelihood for Scale and Shape. Call: `function Gpd_Score (Data : Real_Array; Threshold, Scale, Shape : Real) return Derivative_Result`. Data, Threshold and Scale are in the units of your data. `Invalid_Input` or `No_Value`. Example: `Likelihood.Gpd_Score (Data, Threshold, Scale, Shape)`.

### Gpd_Observed_Information
Gives the negative second derivatives of the GPD log-likelihood, for standard errors. Call: `function Gpd_Observed_Information (Data : Real_Array; Threshold, Scale, Shape : Real) return Derivative_Result`. Four values in row order: Scale, Shape. Errors as for `Gpd_Score`. Example: `Likelihood.Gpd_Observed_Information (Data, Threshold, Scale, Shape)`.

### Runs_Cluster_Count
Counts the clusters of values above a threshold. A run of Run values below the threshold ends a cluster. Call: `function Runs_Cluster_Count (Data : Data_Array; Threshold : Real; Run : Natural) return Count_Result`. Run is a count. `Invalid_Input` for bad data or threshold. Example: `Threshold.Runs_Cluster_Count (Data, 10.0, 2)`.

### Runs_Extremal_Index
Estimates the extremal index with the runs method: the clusters divided by the exceedances. Call: `function Runs_Extremal_Index (Data : Data_Array; Threshold : Real; Run : Natural) return Types.Result`. The result has no unit. `Invalid_Input` for bad data; `No_Value` if there is no exceedance. Example: `Threshold.Runs_Extremal_Index (Data, 10.0, 2)`.

### Intervals_Extremal_Index
Estimates the extremal index with the intervals method. The result is at most 1. Call: `function Intervals_Extremal_Index (Data : Data_Array; Threshold : Real) return Types.Result`. The result has no unit. `Invalid_Input` for bad data; `No_Value` for fewer than two exceedances. Example: `Threshold.Intervals_Extremal_Index (Data, 10.0)`.

### Gev_L_Kurtosis
**In plain words:** Tells you how heavy the tails of a GEV curve are, from its shape alone. Call: `function Gev_L_Kurtosis (Shape : Real) return Types.Result` in `Ricemath_Extreme.Moments`. The result has no unit. `Invalid_Input` for a shape that is not finite; `No_Value` if it is not defined. Example: `Mo.Gev_L_Kurtosis (0.1)` gives `0.1797434512`.

### Gpd_L_Kurtosis
**In plain words:** The same measure for a GPD curve. Call: `function Gpd_L_Kurtosis (Shape : Real) return Types.Result` in `Ricemath_Extreme.Moments`. The result has no unit; errors as for Gev_L_Kurtosis. Example: `Mo.Gpd_L_Kurtosis (0.1)` gives `0.2042440318`.

### Gev_Return_Level_Gradient
**In plain words:** Tells you how a GEV return level moves when each parameter moves. Use it for an error band by the delta method. Call: `function Gev_Return_Level_Gradient (Period, Loc, Scale, Shape : Real) return Gradient_Result` in `Ricemath_Extreme.Return_Level`. The value is an array of three: the change per unit of Loc, Scale and Shape, in the unit of the data per parameter unit. Errors as for Gev_Return_Level; `No_Value` for a component that is not finite. Example: `Rl.Gev_Return_Level_Gradient (100.0, 0.0, 1.0, 0.1)` gives `1.0000000000 5.8409762380 14.4610922128`.

### Gpd_Return_Level_Gradient
**In plain words:** The same for a GPD return level, with the order rate, scale, shape. Call: `function Gpd_Return_Level_Gradient (Period, Rate, Threshold, Scale, Shape : Real) return Gradient_Result` in `Ricemath_Extreme.Return_Level`. Errors as for Gpd_Return_Level. Example: `Rl.Gpd_Return_Level_Gradient (100.0, 0.1, 10.0, 1.0, 0.1)` gives `12.5892541179 2.5892541179 3.0952876845`.

### Gev_Return_Period
**In plain words:** Tells you how many blocks pass on average between two events that pass a level. It is the inverse of the return level. Call: `function Gev_Return_Period (Level, Loc, Scale, Shape : Types.Measured; Correlation : Correlation_Matrix := No_Correlation) return Types.Measured_Result` in `Ricemath_Extreme.Return_Level`. This function has only the measured form: each input has a value and a standard deviation. The result has the period, its standard deviation, the gradient and a note. Errors as for Gev_Return_Level. Example: plain, `Rl.Gev_Return_Level (100.0, 0.5, 1.5, -0.2)`; with uncertainty, `Rl.Gev_Return_Period ((4.0, 0.1), (0.5, 0.01), (1.5, 0.02), (-0.2, 0.01))`.

### Gpd_Return_Period
**In plain words:** The same for a GPD curve, in observations. Call: `function Gpd_Return_Period (Level, Rate, Threshold, Scale, Shape : Types.Measured; Correlation : Correlation_Matrix := No_Correlation) return Types.Measured_Result` in `Ricemath_Extreme.Return_Level`. Errors as for Gpd_Return_Level. Example: `Rl.Gpd_Return_Period ((12.0, 0.1), (0.1, 0.01), (10.0, 0.0), (1.0, 0.02), (0.1, 0.01))`.

### Gev_L_Moments
**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data. This function has only the measured form, with a standard deviation for each input. Call: `function Gev_L_Moments (Loc, Scale, Shape : Types.Measured; Correlation : Correlation_Matrix := No_Correlation) return Types.Measured_Results` in `Ricemath_Extreme.Moments`. The three outputs are L1, L2 and L3, each with value, standard deviation, gradient and note. Errors as for Gev_Mean. Example: `Mo.Gev_L_Moments ((0.5, 0.01), (1.5, 0.02), (-0.2, 0.01))`.

### Gpd_L_Moments
**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data. Call: `function Gpd_L_Moments (Loc, Scale, Shape : Types.Measured; Correlation : Correlation_Matrix := No_Correlation) return Types.Measured_Results` in `Ricemath_Extreme.Moments`. Errors as for Gpd_Mean. Example: `Mo.Gpd_L_Moments ((0.0, 0.0), (1.0, 0.02), (0.1, 0.01))`.

### Uncertain inputs
Each function that has an uncertainty form in the C header has a measured overload in Ada: Gev_Pdf, Gev_Ln_Pdf, Gev_Cdf, Gev_Sf, Gev_Quantile, the same for the GPD, Gev_Mean, Gev_Variance, Gpd_Mean, Gpd_Variance, Gev_L_Kurtosis, Gpd_L_Kurtosis, Gev_Return_Level, Gpd_Return_Level, Gev_Return_Period, Gpd_Return_Period, Gpd_Mean_Excess, Gev_L_Moments, Gpd_L_Moments, Gev_Return_Level_Gradient and Gpd_Return_Level_Gradient. Give each input as a `Types.Measured` (value, standard deviation) and, if the inputs are linked, a `Correlation_Matrix`. A plain call and a call with uncertainty: `Gev.Gev_Cdf (1.2, 0.5, 1.5, -0.7)` and `Gev.Gev_Cdf ((1.2, 0.1), (0.5, 0.0), (1.5, 0.1), (-0.7, 0.0))`. The result holds the value, the standard deviation, the gradient and the note (`Near_Limit` or `Unavailable`).

### Hill_Estimator
**In plain words:** Estimates how heavy the upper tail is from the K largest values. Call: `function Hill_Estimator (Data : Data_Array; K : Natural) return Types.Result` in `Ricemath_Extreme.Threshold`. `Data : Data_Array` is ascending, `K` is a count of the largest values, the result has no unit. `Invalid_Input` for non-finite or unsorted data or a bad K; `No_Value` if the result is not defined. Example: for the values 1.0 to 16.0 and K 4, `Th.Hill_Estimator (D, 4)` gives `0.1862547528`.

### Moment_Estimator
**In plain words:** Estimates the tail index of any sign (light or heavy tail) from the K largest values. Call: `function Moment_Estimator (Data : Data_Array; K : Natural) return Types.Result`. `Data : Data_Array` is ascending, `K` is a count of the largest values, the result has no unit. `Invalid_Input` for non-finite or unsorted data or a bad K; `No_Value` if the result is not defined. Example: same data and K, `Th.Moment_Estimator (D, 4)` gives `-2.2094796875`.

### Pickands_Estimator
**In plain words:** Estimates the tail index from three ranks of the sorted data: K, 2K and 4K. Call: `function Pickands_Estimator (Data : Data_Array; K : Natural) return Types.Result`. The result has no unit. `Invalid_Input` for bad data or a K that is not between 1 and a quarter of the length; `No_Value` for a zero rank gap. Example: same data and K 2, `Th.Pickands_Estimator (D, 2)` gives `-1.0000000000`.

### Gev_Return_Level_Variance
**In plain words:** Estimates the variance of a GEV return level by the delta method. Call: `function Gev_Return_Level_Variance (Period, Loc, Scale, Shape : Real; Cov : Cov_Matrix) return Types.Result` in `Ricemath_Extreme.Return_Level`. `Invalid_Input` for a bad parameter or non-symmetric/non-finite covariance matrix; `No_Value` if the variance is negative or not finite. Example: `Rl.Gev_Return_Level_Variance (10.0, 0.0, 1.0, 0.1, Cov)`.

### Gev_Return_Level_Interval
**In plain words:** Computes a symmetric delta-method confidence interval for a GEV return level. Call: `function Gev_Return_Level_Interval (Period, Loc, Scale, Shape : Real; Cov : Cov_Matrix; Z : Real) return Bounds_Result` in `Ricemath_Extreme.Return_Level`. `Invalid_Input` for a bad parameter, covariance matrix, or non-positive Z; `No_Value` if the variance is negative or not finite. Example: `Rl.Gev_Return_Level_Interval (10.0, 0.0, 1.0, 0.1, Cov, 1.96)`.

### Gpd_Return_Level_Variance
**In plain words:** Estimates the variance of a GPD return level by the delta method. Call: `function Gpd_Return_Level_Variance (Period, Rate, Threshold, Scale, Shape : Real; Cov : Cov_Matrix) return Types.Result` in `Ricemath_Extreme.Return_Level`. `Invalid_Input` for a bad parameter or non-symmetric/non-finite covariance matrix; `No_Value` if the variance is negative or not finite. Example: `Rl.Gpd_Return_Level_Variance (10.0, 1.0, 0.0, 1.0, 0.1, Cov)`.

### Gpd_Return_Level_Interval
**In plain words:** Computes a symmetric delta-method confidence interval for a GPD return level. Call: `function Gpd_Return_Level_Interval (Period, Rate, Threshold, Scale, Shape : Real; Cov : Cov_Matrix; Z : Real) return Bounds_Result` in `Ricemath_Extreme.Return_Level`. `Invalid_Input` for a bad parameter, covariance matrix, or non-positive Z; `No_Value` if the variance is negative or not finite. Example: `Rl.Gpd_Return_Level_Interval (10.0, 1.0, 0.0, 1.0, 0.1, Cov, 1.96)`.

### Gpd_Profile_Log_Likelihood
**In plain words:** Evaluates the GPD profile log-likelihood at a fixed shape parameter. Call: `function Gpd_Profile_Log_Likelihood (Data : Real_Array; Threshold, Shape : Real) return Profile_Result` in `Ricemath_Extreme.Gpd_Mle`. `Invalid_Input` for bad data, threshold, or shape; `No_Value` if the profile has no maximum. Example: `G.Gpd_Profile_Log_Likelihood (D, 5.0, 0.1)`.

### Gpd_Shape_Profile_Interval
**In plain words:** Computes a profile-likelihood confidence interval for the GPD shape parameter. Call: `function Gpd_Shape_Profile_Interval (Data : Real_Array; Threshold, Critical : Real) return Interval_Result` in `Ricemath_Extreme.Gpd_Mle`. `Invalid_Input` for bad data, threshold, or non-positive critical value; `No_Value` if the interval is not found. Example: `G.Gpd_Shape_Profile_Interval (D, 5.0, 3.841458820694124)`.

Not in this language: gev_l_moments gpd_l_moments gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

## Release notes

Version 0.1.1: the first Ada release. It has the distributions, moments, likelihoods and return levels, and the maximum likelihood fits.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
