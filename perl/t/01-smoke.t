package main;
use strict;
use warnings;
use Test2::V0;
use version ();
use File::Spec;
use File::Temp              qw(tempdir);
use File::Path              qw(make_path);
use Carp                    qw(croak);
use Math::RiceMath::Extreme ();

# Given the release version, when parsed strictly, then the CPAN version is v0.1.1.
ok( version::is_strict($Math::RiceMath::Extreme::VERSION), q{strict version} );
is( $Math::RiceMath::Extreme::VERSION, q{v0.1.1}, q{release version} );

# Given a platform, when filenames are requested, then native suffixes and order agree.
is( [ Math::RiceMath::Extreme::library_names(q{linux}) ],
    [q{libricemath_extreme_capi.so}], q{Linux} );
is( [ Math::RiceMath::Extreme::library_names(q{darwin}) ],
    [q{libricemath_extreme_capi.dylib}], q{macOS} );
is( [ Math::RiceMath::Extreme::library_names(q{MSWin32}) ],
    [qw(ricemath_extreme_capi.dll libricemath_extreme_capi.dll)], q{Windows} );

# Given an explicit missing file, when discovered, then no fallback hides the error.
{
    local $ENV{RICEMATH_EXTREME_LIB} = File::Spec->catfile( tempdir( CLEANUP => 1 ), q{missing} );
    my $error = dies { Math::RiceMath::Extreme::find_library() };
    isa_ok( $error, [q{Math::RiceMath::Extreme::Error::LibraryNotFound}] );
    like( "$error", qr/RICEMATH_EXTREME_LIB/xms, q{override named} );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-extreme/releases}xms,
        q{prebuilt archive URL}
    );
}

# Given no installed library, when discovery completes, then the error gives install help.
# Tests below isolate each discovery tier without loading the placeholder files as code.
sub touch_library {
    my ($dir) = @_;
    make_path($dir);
    my ($name) = Math::RiceMath::Extreme::library_names();
    my $path = File::Spec->catfile( $dir, $name );
    open my $fh, q{>}, $path or croak $!;
    close $fh or croak $!;
    return $path;
}

{
    my $temp     = tempdir( CLEANUP => 1 );
    my $override = touch_library( File::Spec->catdir( $temp, q{override} ) );
    my $alien    = touch_library( File::Spec->catdir( $temp, q{alien} ) );
    my $share
        = touch_library( File::Spec->catdir( $temp, qw(auto share dist Math-RiceMath-Extreme) ) );
    my $check  = touch_library( File::Spec->catdir( $temp, q{check} ) );
    my $system = touch_library( File::Spec->catdir( $temp, q{system} ) );
    my $repo   = touch_library( File::Spec->catdir( $temp, q{repo} ) );
    local @INC                                    = ( $temp, @INC );
    local $ENV{RICEMATH_EXTREME_LIB}              = $override;
    local *Math::RiceMath::Extreme::alien_library = sub { return $alien };
    local *Math::RiceMath::Extreme::check_library = sub { return $check };
    local *Math::RiceMath::Extreme::system_dirs
        = sub { return File::Spec->catdir( $temp, q{system} ) };
    local *Math::RiceMath::Extreme::repo_dirs = sub { return File::Spec->catdir( $temp, q{repo} ) };
    is( Math::RiceMath::Extreme::find_library(), $override, q{override first} );
    local $ENV{RICEMATH_EXTREME_LIB} = q{};
    is( Math::RiceMath::Extreme::find_library(), $alien, q{Alien before share} );
    $alien = undef;
    is( Math::RiceMath::Extreme::find_library(), $share, q{share before CheckLib} );
    local @INC = ();
    is( Math::RiceMath::Extreme::find_library(), $check, q{CheckLib before system} );
    $check = undef;
    is( Math::RiceMath::Extreme::find_library(), $system, q{system before repository} );
    local *Math::RiceMath::Extreme::system_dirs = sub { return () };
    is( Math::RiceMath::Extreme::find_library(), $repo, q{repository fallback} );
    local *Math::RiceMath::Extreme::repo_dirs = sub { return () };
    my $error = dies { Math::RiceMath::Extreme::find_library() };
    isa_ok( $error, [q{Math::RiceMath::Extreme::Error::LibraryNotFound}] );
    my ($name) = Math::RiceMath::Extreme::library_names();
    like( "$error", qr/\Q$name\E/xms, q{missing platform filename} );
}

# Given optional providers, when installed, then their existing library files are used.
{
    my $temp = tempdir( CLEANUP => 1 );
    my $path = touch_library($temp);
    local $INC{'Alien/RiceMath.pm'}      = __FILE__;
    local $INC{'FFI/CheckLib.pm'}        = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { return $path };
    local *Alien::RiceMath::dist_dir     = sub { return $temp };
    local *FFI::CheckLib::find_lib       = sub { return $path };
    is( Math::RiceMath::Extreme::alien_library(), $path, q{Alien dynamic libraries} );
    is( Math::RiceMath::Extreme::check_library(), $path, q{optional CheckLib result} );
    local *Alien::RiceMath::dynamic_libs = sub { croak q{unusable provider} };
    is( Math::RiceMath::Extreme::alien_library(), $path, q{Alien directory fallback} );
    local *Alien::RiceMath::dist_dir = sub { croak q{unusable directory} };
    is( Math::RiceMath::Extreme::alien_library(), undef, q{broken Alien is optional} );
    local *FFI::CheckLib::find_lib = sub { return File::Spec->catfile( $temp, q{missing} ) };
    is( Math::RiceMath::Extreme::check_library(), undef, q{missing CheckLib file ignored} );
}

# Given a library search environment, when scanned, then its directory order is retained.
{
    my $temp = tempdir( CLEANUP => 1 );
    my $path = touch_library($temp);
    local $ENV{LD_LIBRARY_PATH}   = $temp;
    local $ENV{DYLD_LIBRARY_PATH} = $temp;
    local $ENV{PATH}              = $temp;
    my @dirs = Math::RiceMath::Extreme::system_dirs();
    is( $dirs[0],                                     $temp, q{platform environment path first} );
    is( Math::RiceMath::Extreme::scan_library(@dirs), $path, q{environment library found} );
}

# Given an installed native library, when public calls run, then core identities hold.
subtest q{live FFI} => sub {
    my $path = eval { Math::RiceMath::Extreme::find_library() };
    if ( !$path ) {
        diag q{No native library installed; discovery tests still run.};
        plan skip_all => q{native library not installed};
    }
    my $cdf = Math::RiceMath::Extreme::gev_cdf( 0, 0, 1, 0 );
    my $sf  = Math::RiceMath::Extreme::gev_sf( 0, 0, 1, 0 );
    ok( abs( $cdf + $sf - 1 ) < 1e-14, q{CDF and survival sum to one} );
    my $x = Math::RiceMath::Extreme::gev_quantile( $cdf, 0, 1, 0 );
    ok( abs($x) < 1e-14, q{quantile round trip} );
    done_testing;
};
done_testing;
1;
