#<<<
package Math::RiceMath::Extreme::FFI;
use strict;
use warnings;

package Math::RiceMath::Extreme::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.
use strict;
use warnings;

sub define {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import;
    return record_layout_1(
        sint32         => q{code},
        uint32         => q{set},
        uint64         => q{expected},
        uint64         => q{found},
        uint64         => q{index},
        double         => q{expected_value},
        double         => q{found_value},
        q{string(32)}  => q{field},
        q{string(128)} => q{reason},
    );
}

package Math::RiceMath::Extreme::FFI::Params;    ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.

sub define {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import;
    return record_layout_1( double => q{loc}, double => q{scale}, double => q{shape} );
}

package Math::RiceMath::Extreme::FFI::Params32;    ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.

sub define {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import;
    return record_layout_1( float => q{loc}, float => q{scale}, float => q{shape} );
}

package Math::RiceMath::Extreme::FFI::LMoments;    ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.

sub define {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import;
    return record_layout_1( double => q{l1}, double => q{l2}, double => q{l3}, double => q{t3} );
}

package Math::RiceMath::Extreme::FFI::LMoments32;    ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.

sub define {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import;
    return record_layout_1( float => q{l1}, float => q{l2}, float => q{l3}, float => q{t3} );
}

package Math::RiceMath::Extreme::FFI::MeasuredOut;    ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.

sub define {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import;
    return record_layout_1( double => q{value}, double => q{std_dev}, sint32 => q{note}, sint32 => q{pad} );
}

package Math::RiceMath::Extreme::FFI::MeasuredOut32;    ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.

sub define {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import;
    return record_layout_1( float => q{value}, float => q{std_dev}, sint32 => q{note} );
}

package Math::RiceMath::Extreme::FFI;                ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.
#>>>
use Carp         qw(croak carp);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::Extreme::Error;

my $ffi;

sub library {
    return $ffi if $ffi;
    require Math::RiceMath::Extreme;
    my $path = Math::RiceMath::Extreme::find_library();
    require FFI::Platypus;
    for my $class (qw(Detail Params Params32 LMoments LMoments32 MeasuredOut MeasuredOut32)) {
        my $define = __PACKAGE__ . "::${class}::define";
        no strict q{refs};    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Named exports.
        &{$define}();
    }
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    return $ffi;
}

sub input_types {
    my ( $names, $type ) = @_;
    my @types;
    for my $name ( @{$names} ) {
        push @types,
              $name eq q{data}                                  ? ( "$type\[\]", q{size_t} )
            : $name eq q{cov}                                   ? "$type\[9\]"
            : $name eq q{r} || $name eq q{run} || $name eq q{k} ? q{size_t}
            :                                                     $type;
    }
    return @types;
}

sub prepare {
    my ( $names, @args ) = @_;
    croak q{wrong argument count} if @args != @{$names};
    for my $i ( 0 .. $#{$names} ) {
        next if $names->[$i] ne q{cov};
        my $cov = $args[$i];
        croak q{cov must be a 3 by 3 array reference}
            if ref $cov ne q{ARRAY}
            || @{$cov} != 3
            || grep { ref $_ ne q{ARRAY} || @{$_} != 3 } @{$cov};
        $args[$i] = [ map { @{$_} } @{$cov} ];
    }
    if ( @{$names} && $names->[0] eq q{data} ) {
        my $data = shift @args;
        croak q{data must be an array reference} if ref $data ne q{ARRAY};
        unshift @args, ( @{$data} ? $data : [0] ), scalar @{$data};
    }
    return @args;
}

sub decode {
    my ( $output, $out, $slots ) = @_;
    return { map { $_ => $out->$_ } qw(loc scale shape) } if $output eq q{params};
    return { map { $_ => $out->$_ } qw(l1 l2 l3 t3) }     if $output eq q{lmoments};
    return [ map { $_->[0] } @{$slots} ] if $output eq q{gradient};
    return $out->[0]                     if $output eq q{count} || $output == 1;
    return [ [ @{$out}[ 0 .. 2 ] ], [ @{$out}[ 3 .. 5 ] ], [ @{$out}[ 6 .. 8 ] ] ] if $output == 9;
    return [ [ @{$out}[ 0 .. 1 ] ], [ @{$out}[ 2 .. 3 ] ] ]                        if $output == 4;
    return $out;
}

sub binding {
    my ( $c_name, $names, $output, $single ) = @_;
    my $type         = $single                ? q{float}    : q{double};
    my $layout       = $output eq q{lmoments} ? q{LMoments} : q{Params};
    my $record_class = __PACKAGE__ . q{::} . $layout . ( $single ? q{32} : q{} );
    my $structured   = $output eq q{params} || $output eq q{lmoments};
    my $gradient     = $output eq q{gradient};
    my $length       = $structured ? 1 : $gradient ? 3 : $output eq q{count} ? 1 : $output;
    my $out_type
        = $structured         ? "record($record_class)*"
        : $output eq q{count} ? q{size_t[1]}
        :                       "$type\[$length\]";
    my @outputs  = $gradient ? ( ("$type\[1\]") x 3 ) : ($out_type);
    my $function = library()->function(
        $c_name,
        [   input_types( $names, $type ), @outputs,
            q{record(Math::RiceMath::Extreme::FFI::Detail)*}
        ],
        q{sint32}
    );
    return sub {
        my @args   = prepare( $names, @_ );
        my $detail = Math::RiceMath::Extreme::FFI::Detail->new;
        my $out    = $structured ? $record_class->new : [ (0) x $length ];
        my @slots  = $gradient   ? map { [0] } 1 .. 3 : ($out);
        my $code   = $function->call( @args, @slots, $detail );
        Math::RiceMath::Extreme::Error->from_detail($detail) if $code;
        return decode( $output, $out, \@slots );
    };
}

my $infinity = 9**9**9;

sub measured_fail {
    my (%fields) = @_;
    return Math::RiceMath::Extreme::Error::InvalidInput->throw(%fields);
}

# Reads one argument: a plain number is exact; a record is a measured input.
sub measured_input {
    my ( $arg, $name, $position ) = @_;
    if ( !ref $arg ) {
        measured_fail(
            field    => $name,
            position => $position,
            reason   => qq{$name must be a number}
        ) if !defined $arg || !looks_like_number($arg);
        return ( $arg + 0, 0 );
    }
    my $class = blessed $arg;
    measured_fail(
        field    => $name,
        position => $position,
        reason   =>
            qq{$name is a $class object. Uncertain objects are not accepted because they carry }
            . q{correlations that this call would lose; pass { value => ..., std_dev => ... } records }
            . q{for independent inputs, or use the gradient with your own covariance}
    ) if defined $class && $class =~ /Uncertain/xms;
    measured_fail(
        field    => $name,
        position => $position,
        reason   => qq{$name must be a number or a } . q{{ value, std_dev } record}
    ) if ref $arg ne q{HASH};
    for my $key ( sort keys %{$arg} ) {
        measured_fail(
            field    => $name,
            position => $position,
            reason   => qq{$name record has the unknown key $key}
        ) if $key ne q{value} && $key ne q{std_dev};
    }
    my ( $value, $sd ) = @{$arg}{qw(value std_dev)};
    measured_fail(
        field    => $name,
        position => $position,
        reason   => qq{$name record needs a numeric value}
    ) if !defined $value || ref $value || !looks_like_number($value);
    measured_fail(
        field    => q{std_dev},
        position => $position,
        reason   => qq{std_dev of $name must be finite and not negative}
        )
        if !defined $sd
        || ref $sd
        || !looks_like_number($sd)
        || $sd + 0 != $sd + 0
        || $sd + 0 == $infinity
        || $sd + 0 < 0;
    return ( $value + 0, $sd + 0 );
}

sub measured_binding {
    my ( $c_name, $names, $labels, $single ) = @_;
    my $type     = $single ? q{float} : q{double};
    my $class    = __PACKAGE__ . ( $single ? q{::MeasuredOut32} : q{::MeasuredOut} );
    my $inputs   = scalar @{$names};
    my $outputs  = scalar @{$labels};
    my $function = library()->function(
        $c_name . q{_propagate},
        [   "$type\[$inputs\]",
            "$type\[$inputs\]",
            q{opaque},
            ("record($class)*") x $outputs,
            "$type\[" . ( $outputs * $inputs ) . q{]},
            q{record(Math::RiceMath::Extreme::FFI::Detail)*}
        ],
        q{sint32}
    );
    return sub {
        my @args = @_;
        croak q{wrong argument count} if @args != $inputs;
        my ( @value, @sd );
        for my $i ( 0 .. $#args ) {
            my ( $v, $s ) = measured_input( $args[$i], $names->[$i], $i );
            push @value, $v;
            push @sd,    $s;
        }
        my $detail = Math::RiceMath::Extreme::FFI::Detail->new;
        my @out    = map { $class->new } 1 .. $outputs;
        my $grad   = [ (0) x ( $outputs * $inputs ) ];
        my $code   = $function->call( \@value, \@sd, undef, @out, $grad, $detail );
        Math::RiceMath::Extreme::Error->from_detail($detail) if $code;
        return measured_decode( $names, $labels, \@out, $grad, $detail );
    };
}

sub measured_decode {
    my ( $names, $labels, $out, $grad, $detail ) = @_;
    my $inputs = scalar @{$names};
    my ( %result, %unavailable, %warned );
    for my $j ( 0 .. $#{$labels} ) {
        my $note = $out->[$j]->note;
        my $kind = $note & 255;
        if ( $kind == 2 ) {
            my $reason = $detail->reason;
            $reason =~ s/\x00.*\z//xms;
            $unavailable{ $labels->[$j] } = length $reason ? $reason : q{unavailable};
            $result{ $labels->[$j] }      = { value => undef, std_dev => undef, gradient => undef };
            next;
        }
        if ( $kind == 1 && !$warned{$note}++ ) {
            my $position = ( $note >> 8 ) - 1;
            my $name
                = $position >= 0 && defined $names->[$position] ? $names->[$position] : q{an input};
            carp qq{near_limit: $name};
        }
        $result{ $labels->[$j] } = {
            value    => $out->[$j]->value,
            std_dev  => $out->[$j]->std_dev,
            gradient => [ @{$grad}[ $j * $inputs .. $j * $inputs + $inputs - 1 ] ],
        };
    }
    my $answer = @{$labels} == 1 && $labels->[0] eq q{value} ? $result{value} : \%result;
    $answer->{unavailable} = \%unavailable if %unavailable;
    return $answer;
}

1;

__END__

=head1 NAME

Math::RiceMath::Extreme::FFI - internal C loader and record layouts

Uses the cross-platform discovery in L<Math::RiceMath::Extreme>. Each call owns its
result and error storage; samples are array references.

=cut
