package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Cwd        qw(getcwd);
use File::Copy qw(copy);
use File::Find ();
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);

if (!-e "$Bin/../../.git") {
    plan skip_all => q{repository checkout required};
}

my ($make) = grep { -x $_ } map { File::Spec->catfile( $_, q{make} ) } File::Spec->path;
if ( !$make ) {
    skip_all q{make is not installed};
}

# Run a command in the current directory; return its exit status and its output.
sub run {
    my @command = @_;
    open my $pipe, q{-|}, @command or croak "run: $!";
    local $/ = undef;
    my $text = <$pipe>;
    close $pipe;
    return ( $? >> 8, $text // q{} );
}

# Given a copy of perl/ outside the tree, when the dist steps run, then each one works.
my $source = File::Spec->catdir( $Bin, File::Spec->updir );
my $temp   = tempdir( CLEANUP => 1 );
my $copy   = File::Spec->catdir( $temp, q{perl} );
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            my $rel = File::Spec->abs2rel( $File::Find::name, $source );
            return if $rel =~ m{\A(?:blib|pm_to_blib|Makefile\z|MYMETA)}xms;
            my $target = File::Spec->catfile( $copy, $rel );
            if ( -d $File::Find::name ) { make_path($target); }
            else                        { copy( $File::Find::name, $target ) or croak "copy: $!"; }
        },
    },
    $source,
);

my $here = getcwd();
chdir $copy or croak "chdir: $!";
my ( $status, $output ) = run( $^X, q{Makefile.PL} );
is( $status, 0, 'perl Makefile.PL works' ) or diag $output;
( $status, $output ) = run( $make, q{distcheck} );
is( $status, 0, 'make distcheck works' ) or diag $output;
unlike( $output, qr/Not\ in\ MANIFEST|No\ such\ file/xms, 'distcheck reports no MANIFEST gap' );
( $status, $output ) = run( $make, q{dist} );
is( $status, 0, 'make dist works' ) or diag $output;
my @tarballs = glob q{Math-RiceMath-Extreme-*.tar.gz};
is( \@tarballs, [q{Math-RiceMath-Extreme-v0.1.1.tar.gz}], 'release tarball name' );
chdir $here or croak "chdir: $!";

done_testing;

1;
