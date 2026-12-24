package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Extreme qw(gev_cdf gev_cdf_f32 gev_mean gev_l_moments
    gev_return_level_gradient);

# Given no installed native library, when the tests start, then they are skipped.
if ( !eval { Math::RiceMath::Extreme::find_library() } ) {
    plan skip_all => q{native library not installed};
}

# Given plain numbers, when the function runs, then it returns a plain number.
my $plain = gev_cdf( 12, 10, 2, 0.1 );
ok( !ref $plain, 'a plain call returns a number' );

# Given records with zero deviation, when the function runs, then the value equals the plain
# result bit for bit and the deviation is zero.
my $exact = gev_cdf( { value => 12, std_dev => 0 }, 10, { value => 2, std_dev => 0 }, 0.1 );
is( $exact->{value},                $plain, 'the nominal value equals the plain result' );
is( $exact->{std_dev},              0,      'an all-exact record gives zero deviation' );
is( scalar @{ $exact->{gradient} }, 4,      'the gradient has one entry per input' );

# Given a measured input, when the function runs, then the deviation is positive and the plain
# arguments keep their order.
my $measured = gev_cdf( 12, 10, 2, { value => 0.1, std_dev => 0.01 } );
is( $measured->{value}, $plain, 'the nominal value is the plain result' );
ok( $measured->{std_dev} > 0, 'a measured input gives a positive deviation' );

# Given an f32 call, when records are passed, then the f32 form answers.
my $single = gev_cdf_f32( 12, 10, 2, { value => 0.1, std_dev => 0.01 } );
ok( $single->{std_dev} > 0, 'the f32 form accepts records' );

# Given several outputs, when a record is passed, then each output has its own hash.
my $moments = gev_l_moments( 10, 2, { value => 0.1, std_dev => 0.01 } );
ok( exists $moments->{$_}{std_dev}, "$_ has a deviation" ) for qw(l1 l2 l3);
my $gradient = gev_return_level_gradient( 100, 10, 2, { value => 0.1, std_dev => 0.01 } );
ok( exists $gradient->{$_}{value}, "$_ has a value" ) for qw(loc scale shape);

# Given a bad deviation, when the function runs, then InvalidInput names std_dev.
for my $bad ( -1, 9**9**9, ( 9**9**9 ) / ( 9**9**9 ) ) {
    my $error = dies { gev_cdf( { value => 12, std_dev => $bad }, 10, 2, 0.1 ) };
    isa_ok(
        $error,
        ['Math::RiceMath::Extreme::Error::InvalidInput'],
        'a bad deviation is rejected'
    );
    is( $error->field, 'std_dev', 'the error names std_dev' );
}

# Given an Uncertain object, when the function runs, then the reason explains correlation loss.
my $object  = bless {}, 'Math::RiceMath::Uncertain';
my $refused = dies { gev_cdf( $object, 10, 2, 0.1 ) };
like( "$refused", qr/correlation/xms, 'the reason explains the correlation loss' );

# Given an out-of-range nominal input, when the function runs, then the core error is thrown.
isa_ok(
    dies { gev_cdf( 12, 10, { value => -2, std_dev => 0.1 }, 0.1 ) },
    ['Math::RiceMath::Extreme::Error::InvalidInput'],
    'a bad nominal value is the plain error'
);

# Given an interval that leaves the range, when the function runs, then it warns near_limit.
my @warnings;
{
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $near = gev_mean( 10, { value => 1, std_dev => 0.1 }, { value => 0.9, std_dev => 0.06 } );
    ok( defined $near->{value}, 'the full result is returned' );
}
like( join( q{}, @warnings ), qr/near_limit:\ shape/xms, 'the warning names the input' );

done_testing;

1;
