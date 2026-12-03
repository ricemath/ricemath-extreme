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
    [ q{gev_mean},         q{rm_extreme_gev_mean},         [qw(loc scale shape)], q{1} ],
    [ q{gev_variance},     q{rm_extreme_gev_variance},     [qw(loc scale shape)], q{1} ],
    [ q{gpd_mean},         q{rm_extreme_gpd_mean},         [qw(loc scale shape)], q{1} ],
    [ q{gpd_variance},     q{rm_extreme_gpd_variance},     [qw(loc scale shape)], q{1} ],
    [ q{gev_l_moments},    q{rm_extreme_gev_l_moments},    [qw(loc scale shape)], q{lmoments} ],
    [ q{gpd_l_moments},    q{rm_extreme_gpd_l_moments},    [qw(loc scale shape)], q{lmoments} ],
    [ q{gev_l_kurtosis},   q{rm_extreme_gev_l_kurtosis},   [qw(shape)],           q{1} ],
    [ q{gpd_l_kurtosis},   q{rm_extreme_gpd_l_kurtosis},   [qw(shape)],           q{1} ],
    [ q{gev_return_level}, q{rm_extreme_gev_return_level}, [qw(period loc scale shape)], q{1} ],
    [   q{gpd_return_level},                     q{rm_extreme_gpd_return_level},
        [qw(period rate threshold scale shape)], q{1}
    ],
    [   q{gev_return_level_gradient}, q{rm_extreme_gev_return_level_gradient},
        [qw(period loc scale shape)], q{gradient}
    ],
    [   q{gev_return_level_variance},     q{rm_extreme_gev_return_level_variance},
        [qw(period loc scale shape cov)], q{1}
    ],
    [   q{gpd_return_level_gradient},            q{rm_extreme_gpd_return_level_gradient},
        [qw(period rate threshold scale shape)], q{gradient}
    ],
    [   q{gpd_return_level_variance},                q{rm_extreme_gpd_return_level_variance},
        [qw(period rate threshold scale shape cov)], q{1}
    ],
    [ q{gev_return_period}, q{rm_extreme_gev_return_period}, [qw(level loc scale shape)], q{1} ],
    [   q{gpd_return_period},                   q{rm_extreme_gpd_return_period},
        [qw(level rate threshold scale shape)], q{1}
    ],
    [   q{gev_return_level_interval},       q{rm_extreme_gev_return_level_interval},
        [qw(period loc scale shape cov z)], q{2}
    ],
    [   q{gpd_return_level_interval},                  q{rm_extreme_gpd_return_level_interval},
        [qw(period rate threshold scale shape cov z)], q{2}
    ],
    [ q{sample_l_moments},   q{rm_extreme_sample_l_moments},   [qw(data)],           q{lmoments} ],
    [ q{gev_fit_pwm},        q{rm_extreme_gev_fit_pwm},        [qw(data)],           q{params} ],
    [ q{gpd_fit_pwm},        q{rm_extreme_gpd_fit_pwm},        [qw(data threshold)], q{params} ],
    [ q{gev_fit_mle},        q{rm_extreme_gev_fit_mle},        [qw(data)],           q{params} ],
    [ q{runs_cluster_count}, q{rm_extreme_runs_cluster_count}, [qw(data threshold run)], q{count} ],
    [ q{runs_extremal_index}, q{rm_extreme_runs_extremal_index}, [qw(data threshold run)], q{1} ],
    [   q{intervals_extremal_index}, q{rm_extreme_intervals_extremal_index},
        [qw(data threshold)],        q{1}
    ],
    [ q{mean_excess},     q{rm_extreme_mean_excess},     [qw(data threshold)],              q{1} ],
    [ q{gpd_mean_excess}, q{rm_extreme_gpd_mean_excess}, [qw(level threshold scale shape)], q{1} ],
    [ q{hill_estimator},  q{rm_extreme_hill_estimator},  [qw(data k)],                      q{1} ],
    [ q{moment_estimator},   q{rm_extreme_moment_estimator},   [qw(data k)],                q{1} ],
    [ q{pickands_estimator}, q{rm_extreme_pickands_estimator}, [qw(data k)],                q{1} ],
);

for my $row (@functions) {
    my ( $name, $c_name, $args, $output ) = @{$row};
    for my $single ( 0, 1 ) {
        my $suffix = $single ? q{_f32} : q{};
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        no strict q{refs}
            ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-defined exports.
        my $bound;
        *{$public} = sub {
            $bound ||= Math::RiceMath::Extreme::FFI::binding( $c_name . $suffix,
                $args, $output, $single );
            return $bound->(@_);
        };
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

Functions use Rust argument order; C<data> is an array reference. C<_f32> uses single
precision. Scalars return numbers; fits return hashes (loc, scale, shape). Scores
return arrays (GEV: loc, scale, shape; GPD: scale, shape); information returns rows.
L-moments return hashes (l1, l2, l3, t3). Gradients return three-element arrays.
Covariance is a 3 by 3 array reference. Counts use nonnegative integers.
Sample L-moments, PWM fits and tail estimators require ascending data.
Profiles return [scale, log_likelihood]; intervals [lower, upper]. Positive xi is a heavy tail.

=head1 FUNCTIONS

    gev_pdf(x, loc, scale, shape), gev_pdf_f32
    gev_ln_pdf(x, loc, scale, shape), gev_ln_pdf_f32
    gev_cdf(x, loc, scale, shape), gev_cdf_f32
    gev_sf(x, loc, scale, shape), gev_sf_f32
    gev_quantile(p, loc, scale, shape), gev_quantile_f32
    gpd_pdf(x, loc, scale, shape), gpd_pdf_f32
    gpd_ln_pdf(x, loc, scale, shape), gpd_ln_pdf_f32
    gpd_cdf(x, loc, scale, shape), gpd_cdf_f32
    gpd_sf(x, loc, scale, shape), gpd_sf_f32
    gpd_quantile(p, loc, scale, shape), gpd_quantile_f32
    gev_log_likelihood(data, loc, scale, shape), gev_log_likelihood_f32
    gpd_log_likelihood(data, threshold, scale, shape), gpd_log_likelihood_f32
    gev_r_largest_log_likelihood(data, r, loc, scale, shape), gev_r_largest_log_likelihood_f32
    point_process_log_likelihood(data, threshold, blocks, loc, scale, shape), point_process_log_likelihood_f32
    gev_score(data, loc, scale, shape), gev_score_f32
    gev_observed_information(data, loc, scale, shape), gev_observed_information_f32
    gpd_score(data, threshold, scale, shape), gpd_score_f32
    gpd_observed_information(data, threshold, scale, shape), gpd_observed_information_f32
    gpd_fit_mle(data, threshold), gpd_fit_mle_f32
    gpd_profile_log_likelihood(data, threshold, shape), gpd_profile_log_likelihood_f32
    gpd_shape_profile_interval(data, threshold, critical), gpd_shape_profile_interval_f32
    gev_mean(loc, scale, shape), gev_mean_f32
    gev_variance(loc, scale, shape), gev_variance_f32
    gpd_mean(loc, scale, shape), gpd_mean_f32
    gpd_variance(loc, scale, shape), gpd_variance_f32

    gev_l_moments(loc, scale, shape), gev_l_moments_f32
    gpd_l_moments(loc, scale, shape), gpd_l_moments_f32
    gev_l_kurtosis(shape), gev_l_kurtosis_f32
    gpd_l_kurtosis(shape), gpd_l_kurtosis_f32
    gev_return_level(period, loc, scale, shape), gev_return_level_f32
    gpd_return_level(period, rate, threshold, scale, shape), gpd_return_level_f32
    gev_return_level_gradient(period, loc, scale, shape), gev_return_level_gradient_f32
    gev_return_level_variance(period, loc, scale, shape, cov), gev_return_level_variance_f32
    gpd_return_level_gradient(period, rate, threshold, scale, shape), gpd_return_level_gradient_f32
    gpd_return_level_variance(period, rate, threshold, scale, shape, cov), gpd_return_level_variance_f32
    gev_return_period(level, loc, scale, shape), gev_return_period_f32
    gpd_return_period(level, rate, threshold, scale, shape), gpd_return_period_f32
    gev_return_level_interval(period, loc, scale, shape, cov, z), gev_return_level_interval_f32
    gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z), gpd_return_level_interval_f32
    sample_l_moments(data), sample_l_moments_f32
    gev_fit_pwm(data), gev_fit_pwm_f32
    gpd_fit_pwm(data, threshold), gpd_fit_pwm_f32
    gev_fit_mle(data), gev_fit_mle_f32
    runs_cluster_count(data, threshold, run), runs_cluster_count_f32
    runs_extremal_index(data, threshold, run), runs_extremal_index_f32
    intervals_extremal_index(data, threshold), intervals_extremal_index_f32
    mean_excess(data, threshold), mean_excess_f32
    gpd_mean_excess(level, threshold, scale, shape), gpd_mean_excess_f32
    hill_estimator(data, k), hill_estimator_f32
    moment_estimator(data, k), moment_estimator_f32
    pickands_estimator(data, k), pickands_estimator_f32

=head1 ERRORS

Nonzero C codes throw L<Math::RiceMath::Extreme::Error> subclasses with caller-owned
C details. Missing libraries throw C<Math::RiceMath::Extreme::Error::LibraryNotFound>
with the environment override and repository default paths. Set C<RICEMATH_EXTREME_LIB>
to an explicit library path, or build the repository release C library first.

=head1 LICENSE

MIT OR Apache-2.0

=cut
