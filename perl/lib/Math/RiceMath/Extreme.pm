package Math::RiceMath::Extreme;

use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Extreme::FFI;

our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = (
    [ q{gev_pdf},            q{rm_extreme_gev_pdf},            [qw(x loc scale shape)],    q{1} ],
    [ q{gev_ln_pdf},         q{rm_extreme_gev_ln_pdf},         [qw(x loc scale shape)],    q{1} ],
    [ q{gev_cdf},            q{rm_extreme_gev_cdf},            [qw(x loc scale shape)],    q{1} ],
    [ q{gev_sf},             q{rm_extreme_gev_sf},             [qw(x loc scale shape)],    q{1} ],
    [ q{gev_quantile},       q{rm_extreme_gev_quantile},       [qw(p loc scale shape)],    q{1} ],
    [ q{gpd_pdf},            q{rm_extreme_gpd_pdf},            [qw(x loc scale shape)],    q{1} ],
    [ q{gpd_ln_pdf},         q{rm_extreme_gpd_ln_pdf},         [qw(x loc scale shape)],    q{1} ],
    [ q{gpd_cdf},            q{rm_extreme_gpd_cdf},            [qw(x loc scale shape)],    q{1} ],
    [ q{gpd_sf},             q{rm_extreme_gpd_sf},             [qw(x loc scale shape)],    q{1} ],
    [ q{gpd_quantile},       q{rm_extreme_gpd_quantile},       [qw(p loc scale shape)],    q{1} ],
    [ q{gev_log_likelihood}, q{rm_extreme_gev_log_likelihood}, [qw(data loc scale shape)], q{1} ],
    [   q{gpd_log_likelihood},            q{rm_extreme_gpd_log_likelihood},
        [qw(data threshold scale shape)], q{1}
    ],
    [   q{gev_r_largest_log_likelihood}, q{rm_extreme_gev_r_largest_log_likelihood},
        [qw(data r loc scale shape)],    q{1}
    ],
    [   q{point_process_log_likelihood},             q{rm_extreme_point_process_log_likelihood},
        [qw(data threshold blocks loc scale shape)], q{1}
    ],
    [ q{gev_score}, q{rm_extreme_gev_score}, [qw(data loc scale shape)], q{3} ],
    [   q{gev_observed_information}, q{rm_extreme_gev_observed_information},
        [qw(data loc scale shape)],  q{9}
    ],
    [ q{gpd_score}, q{rm_extreme_gpd_score}, [qw(data threshold scale shape)], q{2} ],
    [   q{gpd_observed_information},      q{rm_extreme_gpd_observed_information},
        [qw(data threshold scale shape)], q{4}
    ],
    [ q{gpd_fit_mle}, q{rm_extreme_gpd_fit_mle}, [qw(data threshold)], q{params} ],
    [   q{gpd_profile_log_likelihood}, q{rm_extreme_gpd_profile_log_likelihood},
        [qw(data threshold shape)],    q{2}
    ],
    [   q{gpd_shape_profile_interval}, q{rm_extreme_gpd_shape_profile_interval},
        [qw(data threshold critical)], q{2}
    ],
    [ q{gev_mean},     q{rm_extreme_gev_mean},     [qw(loc scale shape)], q{1} ],
    [ q{gev_variance}, q{rm_extreme_gev_variance}, [qw(loc scale shape)], q{1} ],
    [ q{gpd_mean},     q{rm_extreme_gpd_mean},     [qw(loc scale shape)], q{1} ],
    [ q{gpd_variance}, q{rm_extreme_gpd_variance}, [qw(loc scale shape)], q{1} ],
);

for my $row (@functions) {
    my ( $name, $c_name, $args, $output ) = @{$row};
    for my $single ( 0, 1 ) {
        my $suffix = $single ? q{_f32} : q{};
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        no strict q{refs};    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-defined exports.
        *{$public}
            = Math::RiceMath::Extreme::FFI::binding( $c_name . $suffix, $args, $output, $single );
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Extreme - extreme value statistics over the ricemath-extreme C library

=head1 SYNOPSIS

    use Math::RiceMath::Extreme qw(gev_cdf);
    print gev_cdf(0, 0, 1, 0);

=head1 DESCRIPTION

Functions use Rust argument order. C<data> is an array reference. The C<_f32>
variants round inputs and results to single precision. Scalars return numbers;
fits return hashes with C<loc>, C<scale>, C<shape>. Scores return arrays in
parameter order (GEV: loc, scale, shape; GPD: scale, shape); information matrices
return arrays of rows. Profiles return [scale, log_likelihood], and intervals
return [lower, upper]. Shape is xi, positive for a heavy upper tail.

=head1 FUNCTIONS

=over

=item gev_pdf(x, loc, scale, shape), gev_pdf_f32

=item gev_ln_pdf(x, loc, scale, shape), gev_ln_pdf_f32

=item gev_cdf(x, loc, scale, shape), gev_cdf_f32

=item gev_sf(x, loc, scale, shape), gev_sf_f32

=item gev_quantile(p, loc, scale, shape), gev_quantile_f32

=item gpd_pdf(x, loc, scale, shape), gpd_pdf_f32

=item gpd_ln_pdf(x, loc, scale, shape), gpd_ln_pdf_f32

=item gpd_cdf(x, loc, scale, shape), gpd_cdf_f32

=item gpd_sf(x, loc, scale, shape), gpd_sf_f32

=item gpd_quantile(p, loc, scale, shape), gpd_quantile_f32

=item gev_log_likelihood(data, loc, scale, shape), gev_log_likelihood_f32

=item gpd_log_likelihood(data, threshold, scale, shape), gpd_log_likelihood_f32

=item gev_r_largest_log_likelihood(data, r, loc, scale, shape), gev_r_largest_log_likelihood_f32

=item point_process_log_likelihood(data, threshold, blocks, loc, scale, shape), point_process_log_likelihood_f32

=item gev_score(data, loc, scale, shape), gev_score_f32

=item gev_observed_information(data, loc, scale, shape), gev_observed_information_f32

=item gpd_score(data, threshold, scale, shape), gpd_score_f32

=item gpd_observed_information(data, threshold, scale, shape), gpd_observed_information_f32

=item gpd_fit_mle(data, threshold), gpd_fit_mle_f32

=item gpd_profile_log_likelihood(data, threshold, shape), gpd_profile_log_likelihood_f32

=item gpd_shape_profile_interval(data, threshold, critical), gpd_shape_profile_interval_f32

=item gev_mean(loc, scale, shape), gev_mean_f32

=item gev_variance(loc, scale, shape), gev_variance_f32

=item gpd_mean(loc, scale, shape), gpd_mean_f32

=item gpd_variance(loc, scale, shape), gpd_variance_f32

=back

=head1 ERRORS

Nonzero C codes throw L<Math::RiceMath::Extreme::Error> subclasses with caller-owned
C details. Missing libraries throw C<Math::RiceMath::Extreme::Error::LibraryNotFound>
with the environment override and repository default paths. Set C<RICEMATH_EXTREME_LIB>
to an explicit library path, or build the repository release C library first.

=head1 LICENSE

MIT OR Apache-2.0

=cut
