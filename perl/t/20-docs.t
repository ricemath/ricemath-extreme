package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);

my $perl_dir = "$Bin/..";
my $doc_path = "$perl_dir/../docs/perl.md";
my $script   = "$perl_dir/examples/example.pl";

if ( !-f $doc_path ) {
    skip_all q{docs/perl.md is not next to this tree};
}

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close: $!";
    return $text;
}

my $doc    = slurp($doc_path);
my $marker = q{<!-- expected output of perl/examples/example.pl -->};

# Given the document, when the marker is read, then a text block follows it.
my ($want) = $doc =~ m{\Q$marker\E\n+```text\n(.*?)```}xms;
ok( defined $want, 'the marker is followed by a text block' );
$want //= q{};

# Given the example script, when it runs, then every output line equals the document line.
open my $pipe, '-|', $^X, "-I$perl_dir/lib", $script or croak "run: $!";
local $/ = undef;
my $got = <$pipe>;
close $pipe or croak "example.pl failed: $?";
my @got  = split /\n/xms, $got;
my @want = split /\n/xms, $want;
is( scalar @got, scalar @want, 'the output has as many lines as the document block' );

for my $i ( 0 .. ( @got > @want ? $#got : $#want ) ) {
    my $line = $i + 1;
    is( $got[$i], $want[$i], "output line $line equals the document line $line" );
}

# Given the document, when its perl block is read, then it equals the script.
my ($block) = $doc =~ m{```perl\n(.*?)```}xms;
is( $block, slurp($script), 'the perl block equals perl/examples/example.pl' );

# Given the module, when the export list is read, then the document names every name.
require Math::RiceMath::Extreme;
for my $name (@Math::RiceMath::Extreme::EXPORT_OK) {
    ok( index( $doc, "`$name`" ) >= 0, "the document names $name" );
}

done_testing;

1;
