# Math::RiceMath::Extreme

This Perl module calculates extreme value statistics.
It provides GEV and GPD probabilities, quantiles, moments, fits, and return levels.
It uses the RiceMath C library through FFI::Platypus 2.00 or newer.
Perl 5.20 or newer is required.

Get a C library archive for your platform from
[GitHub Releases](https://github.com/ricemath/ricemath-extreme/releases).
Extract the archive.
Set `RICEMATH_EXTREME_LIB` to the full path of its shared library.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.

Install the Perl module with this command after the CPAN release:

```sh
cpanm Math::RiceMath::Extreme
```

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_cdf);
printf "CDF: %.6f\n", gev_cdf(0, 0, 1, 0);
```

An explicit library path takes precedence.
A missing explicit path raises `LibraryNotFound`.
Otherwise the loader checks Alien::RiceMath, installed share directories,
FFI::CheckLib, system library directories, and `target/release/` of a checkout.
Alien::RiceMath and FFI::CheckLib are optional.
The module does not download a native library.

See [the Perl guide](https://github.com/ricemath/ricemath-extreme/blob/HEAD/docs/perl.md).

License: MIT OR Apache-2.0. See `LICENSE`.
