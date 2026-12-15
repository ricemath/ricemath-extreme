# Ada library `ricemath_extreme`

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#vb)

A native Ada 2022 port of the Rust crate, in the folder `ada/`. It works with `Float` and `Long_Float`. Each function gives a `Result`: a value, or an error that says what is wrong.

## Install

With Alire:

```sh
alr with ricemath_extreme
```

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

## Functions

### Gev_Pdf

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**Ada call:** `function Gev_Pdf (X, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Pdf (...)` with the arguments of your data, then test `.Ok`.

### Gev_Ln_Pdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Ada call:** `function Gev_Ln_Pdf (X, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Ln_Pdf (...)` with the arguments of your data, then test `.Ok`.

### Gev_Cdf

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**Ada call:** `function Gev_Cdf (X, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Cdf (...)` with the arguments of your data, then test `.Ok`.

### Gev_Sf

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**Ada call:** `function Gev_Sf (X, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Sf (...)` with the arguments of your data, then test `.Ok`.

### Gev_Quantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Ada call:** `function Gev_Quantile (P, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Quantile (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Pdf

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**Ada call:** `function Gpd_Pdf (X, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Pdf (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Ln_Pdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Ada call:** `function Gpd_Ln_Pdf (X, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Ln_Pdf (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Cdf

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**Ada call:** `function Gpd_Cdf (X, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Cdf (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Sf

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**Ada call:** `function Gpd_Sf (X, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Sf (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Quantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Ada call:** `function Gpd_Quantile (P, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Quantile (...)` with the arguments of your data, then test `.Ok`.

### Gev_Mean

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**Ada call:** `function Gev_Mean (Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Mean (...)` with the arguments of your data, then test `.Ok`.

### Gev_Variance

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**Ada call:** `function Gev_Variance (Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Variance (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Mean

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**Ada call:** `function Gpd_Mean (Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Mean (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Variance

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**Ada call:** `function Gpd_Variance (Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Variance (...)` with the arguments of your data, then test `.Ok`.

### Sample_L_Moments

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**Ada call:** `function Sample_L_Moments (Data : Data_Array) return Moments_Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Sample_L_Moments (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Fit_Mle

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**Ada call:** `function Gpd_Fit_Mle (Data : Real_Array`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Fit_Mle (...)` with the arguments of your data, then test `.Ok`.

### Gev_Log_Likelihood

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**Ada call:** `function Gev_Log_Likelihood (Data : Real_Array`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Log_Likelihood (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Log_Likelihood

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**Ada call:** `function Gpd_Log_Likelihood (Data : Real_Array`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Log_Likelihood (...)` with the arguments of your data, then test `.Ok`.

### Gev_Return_Level

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**Ada call:** `function Gev_Return_Level (Period, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gev_Return_Level (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Return_Level

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

**Ada call:** `function Gpd_Return_Level (Period, Rate, Threshold, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Return_Level (...)` with the arguments of your data, then test `.Ok`.

### Mean_Excess

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**Ada call:** `function Mean_Excess (Data : Data_Array`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Mean_Excess (...)` with the arguments of your data, then test `.Ok`.

### Gpd_Mean_Excess

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

**Ada call:** `function Gpd_Mean_Excess (Level, Threshold, Scale, Shape : Real) return Types.Result`

**Parameters and units:** every `Real` parameter is a finite number in the units of your data. Loc, Scale and Shape are the location, the scale (above 0) and the shape of the distribution. A probability is between 0 and 1.

**Result and errors:** the result is a `Result`. If a parameter is not valid, or the answer is not defined, `Ok` is false and `Failure` names the error kind: `Invalid_Input`, `No_Value` or `No_Convergence`. No exception is raised.

**Example:** `Gev.Gpd_Mean_Excess (...)` with the arguments of your data, then test `.Ok`.

### Gev_R_Largest_Log_Likelihood

**In plain words:** Scores how well a GEV curve fits the r largest values of each block. A higher score is a better fit.

**Ada call:** `function Gev_R_Largest_Log_Likelihood (Data : Real_Array; R : Natural; Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** Data, Loc and Scale are in the units of your data. R counts the values kept for each block. Shape has no unit.

**Result and errors:** the result is a `Result`. `Invalid_Input` for a bad R, data, Loc, Scale or Shape. `No_Value` if a value is outside the support. No exception is raised.

**Example:** `Likelihood.Gev_R_Largest_Log_Likelihood (Data, 2, Loc, Scale, Shape)`, then test `.Ok`.

### Point_Process_Log_Likelihood

**In plain words:** Scores how well a point-process model fits the values above a threshold. A higher score is a better fit.

**Ada call:** `function Point_Process_Log_Likelihood (Data : Real_Array; Threshold, Blocks, Loc, Scale, Shape : Real) return Types.Result`

**Parameters and units:** Data, Threshold, Loc and Scale are in the units of your data. Blocks is the number of blocks. Shape has no unit.

**Result and errors:** the result is a `Result`. `Invalid_Input` for a bad parameter. `No_Value` if a value is outside the support. Empty data is valid. No exception is raised.

**Example:** `Likelihood.Point_Process_Log_Likelihood (Data, Threshold, Blocks, Loc, Scale, Shape)`, then test `.Ok`.

### Gev_Score

**In plain words:** Gives the slope of the GEV log-likelihood for Loc, Scale and Shape.

**Ada call:** `function Gev_Score (Data : Real_Array; Loc, Scale, Shape : Real) return Derivative_Result`

**Parameters and units:** Data, Loc and Scale are in the units of your data. The three values are per unit of each parameter.

**Result and errors:** a `Derivative_Result`. If `Ok` is false, `Failure` names `Invalid_Input` or `No_Value`. No exception is raised.

**Example:** `Likelihood.Gev_Score (Data, Loc, Scale, Shape)`, then test `.Ok`.

### Gev_Observed_Information

**In plain words:** Gives the negative second derivatives of the GEV log-likelihood. Use it for standard errors.

**Ada call:** `function Gev_Observed_Information (Data : Real_Array; Loc, Scale, Shape : Real) return Derivative_Result`

**Parameters and units:** as for `Gev_Score`. The nine values are in row order: Loc, Scale, Shape.

**Result and errors:** a `Derivative_Result`. Errors are as for `Gev_Score`. No exception is raised.

**Example:** `Likelihood.Gev_Observed_Information (Data, Loc, Scale, Shape)`, then test `.Ok`.

### Gpd_Score

**In plain words:** Gives the slope of the GPD log-likelihood for Scale and Shape.

**Ada call:** `function Gpd_Score (Data : Real_Array; Threshold, Scale, Shape : Real) return Derivative_Result`

**Parameters and units:** Data, Threshold and Scale are in the units of your data.

**Result and errors:** a `Derivative_Result`. If `Ok` is false, `Failure` names `Invalid_Input` or `No_Value`. No exception is raised.

**Example:** `Likelihood.Gpd_Score (Data, Threshold, Scale, Shape)`, then test `.Ok`.

### Gpd_Observed_Information

**In plain words:** Gives the negative second derivatives of the GPD log-likelihood. Use it for standard errors.

**Ada call:** `function Gpd_Observed_Information (Data : Real_Array; Threshold, Scale, Shape : Real) return Derivative_Result`

**Parameters and units:** as for `Gpd_Score`. The four values are in row order: Scale, Shape.

**Result and errors:** a `Derivative_Result`. Errors are as for `Gpd_Score`. No exception is raised.

**Example:** `Likelihood.Gpd_Observed_Information (Data, Threshold, Scale, Shape)`, then test `.Ok`.

### Runs_Cluster_Count

**In plain words:** Counts the clusters of values above a threshold. A run of Run values below the threshold ends a cluster.

**Ada call:** `function Runs_Cluster_Count (Data : Data_Array; Threshold : Real; Run : Natural) return Count_Result`

**Parameters and units:** Data and Threshold are in the units of your data. Run is a count.

**Result and errors:** a `Count_Result`. `Invalid_Input` for bad data or threshold. No exception is raised.

**Example:** `Threshold.Runs_Cluster_Count (Data, 10.0, 2)`, then test `.Ok`.

### Runs_Extremal_Index

**In plain words:** Estimates the extremal index with the runs method. It is the clusters divided by the exceedances.

**Ada call:** `function Runs_Extremal_Index (Data : Data_Array; Threshold : Real; Run : Natural) return Types.Result`

**Parameters and units:** as for `Runs_Cluster_Count`. The result has no unit.

**Result and errors:** a `Result`. `Invalid_Input` for bad data or threshold. `No_Value` if there is no exceedance. No exception is raised.

**Example:** `Threshold.Runs_Extremal_Index (Data, 10.0, 2)`, then test `.Ok`.

### Intervals_Extremal_Index

**In plain words:** Estimates the extremal index with the intervals method. The result is at most 1.

**Ada call:** `function Intervals_Extremal_Index (Data : Data_Array; Threshold : Real) return Types.Result`

**Parameters and units:** Data and Threshold are in the units of your data. The result has no unit.

**Result and errors:** a `Result`. `Invalid_Input` for bad data or threshold. `No_Value` for fewer than two exceedances. No exception is raised.

**Example:** `Threshold.Intervals_Extremal_Index (Data, 10.0)`, then test `.Ok`.

Not in this language: gev_l_moments gpd_l_moments gev_fit_pwm gpd_fit_pwm gev_fit_mle

## Release notes

Version 0.1.1: the first Ada release. It has the distributions, moments, likelihoods and return levels, and the maximum likelihood fits.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
