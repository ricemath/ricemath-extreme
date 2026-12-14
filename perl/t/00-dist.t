package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Find ();
use File::Spec;
use FindBin    qw($Bin);
use version    ();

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
my @lines = grep {length} map {s/\s+.*\z//xmsr} <$fh>;
close $fh or croak "close: $!";

for my $f ( sort keys %on_disk ) {
    next if $f =~ /\AMETA\.(?:yml|json)\z/xms;
    next if $f =~ m{\A(?:blib|_build|pm_to_blib|Makefile\z|MYMETA|\.git)}xms;
    ok( ( scalar grep { $_ eq $f } @lines ), "$f is in MANIFEST" );
}
for my $l (@lines) {
    ok( -e "${base}$l", "$l exists" );
}

my $cargo = -f 'Cargo.toml' ? 'Cargo.toml' : '../Cargo.toml';
require Math::RiceMath::Extreme;
ok( version::is_strict($Math::RiceMath::Extreme::VERSION), 'strict CPAN version' );
if ( -f $cargo ) {
    open my $cf, '<', $cargo or croak "Cargo.toml: $!";
    my $want;
    while (<$cf>) {
        if (/\A version \s* = \s* "([^"]+)"/xms) { $want = $1; last }
    }
    close $cf or croak "close: $!";
    ( my $number = $Math::RiceMath::Extreme::VERSION ) =~ s/\Av//xms;
    is( $number, $want, 'VERSION equals Cargo.toml' );
}
ok( Math::RiceMath::Extreme->can('import'), 'module loads' );

# Given the repository workflow, when its release rules are read, then CPAN upload is tag-only.
if ( -e File::Spec->catfile( $Bin, q{..}, q{..}, q{.git} ) ) {
    my $workflow_path = File::Spec->catfile( $Bin, q{..}, q{..}, q{.github}, q{workflows}, q{cpan.yml} );
    if ( !-f $workflow_path ) {
        fail('CPAN publish workflow exists');
    }
    else {
    open my $wf, '<', $workflow_path or croak "${workflow_path}: $!";
    local $/ = undef;
    my $workflow = <$wf>;
    close $wf or croak "close ${workflow_path}: $!";
    pass('CPAN publish workflow exists');
    like( $workflow, qr/tags:\s*\["v\*",\s*"perl-v\*"\]/xms, 'workflow triggers on both release tag forms' );
    like( $workflow, qr/^\s+workflow_dispatch:\s*$/xms, 'workflow supports manual test runs' );
    like( $workflow, qr/^\s+environment:\s+cpan\s*$/xms, 'publish uses the cpan environment' );
    like( $workflow, qr/fastapi\.metacpan\.org\/v1\/release/xms, 'publish checks MetaCPAN for a duplicate' );
    like( $workflow, qr/if:.*github\.event_name\s*==\s*'push'.*refs\/tags\/v.*refs\/tags\/perl-v/xms,
        'publish job is gated on a release tag push' );
    like( $workflow, qr/cpan-upload\s+-u\s+"\$PAUSE_USER"\s+-p\s+"\$PAUSE_PASSWORD"/xms,
        'upload uses the PAUSE credentials' );
    }
}

done_testing;

1;
