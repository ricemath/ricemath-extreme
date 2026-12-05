package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Find ();

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $_;
            ( my $p = $File::Find::name ) =~ s{\A(?:\./)?(?:perl/)?}{}xms;
            $on_disk{$p} = 1;
        },
    },
    -d 'perl' ? 'perl' : q{.},
);

my $base = -d 'perl' ? 'perl/' : q{};
open my $fh, '<', "${base}MANIFEST" or croak "MANIFEST: $!";
my @lines = grep {length} map {s/\s+\z//xmsr} <$fh>;
close $fh or croak "close: $!";

for my $f ( sort keys %on_disk ) {
    next if $f =~ m{\A(?:blib|_build|pm_to_blib|Makefile\z|MYMETA|\.git)}xms;
    ok( ( scalar grep { $_ eq $f } @lines ), "$f is in MANIFEST" );
}
for my $l (@lines) {
    ok( -e "${base}$l", "$l exists" );
}

my $cargo = -f 'Cargo.toml' ? 'Cargo.toml' : '../Cargo.toml';
open my $cf, '<', $cargo or croak "Cargo.toml: $!";
my $want;
while (<$cf>) {
    if (/\A version \s* = \s* "([^"]+)"/xms) { $want = $1; last }
}
close $cf or croak "close: $!";

require Math::RiceMath::Extreme;
is( $Math::RiceMath::Extreme::VERSION, $want, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Extreme->can('import'), 'module loads' );

done_testing;

1;
