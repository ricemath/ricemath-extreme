package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

my $path = $ENV{RICEMATH_EXTREME_RESULTS}
    // croak q{RICEMATH_EXTREME_RESULTS must name the native fixture results};

# Given the native stream, when every public Perl function runs, then all bits and errors agree.
open my $fh, q{<}, $path or croak "RICEMATH_EXTREME_RESULTS: $!";
my $report = Replay::replay($fh);
close $fh or croak $!;
note $_ for @{ $report->{differences} };
note
    "Perl replay: $report->{count} rows, $report->{errors} errors, $report->{mismatches} differences";
is( $report->{mismatches}, 0, q{every R line has equal status, bits and detail field} );
is( $report->{count},      $report->{end}, q{R count equals END} );
is( $report->{missing},    [],             q{every function has a line in both precisions} );
done_testing;
1;
