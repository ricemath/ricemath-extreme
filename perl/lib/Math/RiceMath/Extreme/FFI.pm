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

package Math::RiceMath::Extreme::FFI;                ## no critic (Modules::ProhibitMultiplePackages) -- C records need distinct layout classes.
use File::Basename qw(dirname);
use File::Spec;
use Carp qw(croak);
use Math::RiceMath::Extreme::Error;

my $ffi;

sub library {
    return $ffi if $ffi;
    my $root     = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my $suffix   = $^O eq q{darwin} ? q{dylib} : q{so};
    my $default  = File::Spec->rel2abs("$root/target/release/libricemath_extreme_capi.$suffix");
    my $override = $ENV{RICEMATH_EXTREME_LIB};
    my $path     = $override // $default;
    if ( !-f $path ) {
        Math::RiceMath::Extreme::Error::LibraryNotFound->throw(
                  reason => "C library not found: RICEMATH_EXTREME_LIB="
                . ( $override // q{unset} )
                . "; repository default=$default", );
    }
    require FFI::Platypus;
    for my $class (qw(Detail Params Params32 LMoments LMoments32)) {
        my $define = __PACKAGE__ . "::${class}::define";
        no strict q{refs};    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- records are defined lazily by name.
        &{$define}();
    }
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    return $ffi;
}

sub binding {
    my ( $c_name, $names, $output, $single ) = @_;
    my $type = $single ? q{float} : q{double};
    my @types;
    for my $name ( @{$names} ) {
        push @types,
              $name eq q{data} ? ( "$type\[\]", q{size_t} )
            : $name eq q{r}    ? q{size_t}
            :                    $type;
    }
    my $record_class = __PACKAGE__ . ( $single ? q{::Params32} : q{::Params} );
    my $out_type     = $output eq q{params} ? "record($record_class)*" : "$type\[$output\]";
    my $function
        = library()
        ->function( $c_name,
        [ @types, $out_type, q{record(Math::RiceMath::Extreme::FFI::Detail)*} ], q{sint32} );
    return sub {
        croak q{wrong argument count} if @_ != @{$names};
        my @args = @_;
        if ( @{$names} && $names->[0] eq q{data} ) {
            my $data = shift @args;
            croak q{data must be an array reference} if ref $data ne q{ARRAY};
            unshift @args, ( @{$data} ? $data : [0] ), scalar @{$data};
        }
        my $detail = Math::RiceMath::Extreme::FFI::Detail->new;
        my $out    = $output eq q{params} ? $record_class->new : [ (0) x $output ];
        my $code   = $function->call( @args, $out, $detail );
        Math::RiceMath::Extreme::Error->from_detail($detail)  if $code;
        return { map { $_ => $out->$_ } qw(loc scale shape) } if $output eq q{params};
        return $out->[0]                                      if $output == 1;
        return [ [ @{$out}[ 0 .. 2 ] ], [ @{$out}[ 3 .. 5 ] ], [ @{$out}[ 6 .. 8 ] ] ]
            if $output == 9;
        return [ [ @{$out}[ 0 .. 1 ] ], [ @{$out}[ 2 .. 3 ] ] ] if $output == 4;
        return $out;
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Extreme::FFI - internal C loader and record layouts

Uses C<RICEMATH_EXTREME_LIB> or the repository release library. Each call owns its
result and error storage; samples are array references.

=cut
