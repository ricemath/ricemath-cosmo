package Math::RiceMath::Cosmo::Sets;

use strict;
use warnings;
use FFI::Platypus::Buffer        qw(scalar_to_buffer);
use Math::RiceMath::Cosmo::Error ();
use Math::RiceMath::Cosmo::FFI   ();

package Math::RiceMath::Cosmo::Sets::Values;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI record stays with its users.
use FFI::Platypus::Record;
my @layout;
for my $name (qw(h0 om0 ode0 ob_h2 oc_h2 n_s sigma8)) {
    push @layout, map { ( double => "${name}_$_" ) } qw(value err_plus err_minus);
}
record_layout_1( @layout, map { ( double => $_ ) } qw(t_cmb0 n_eff sum_m_nu_ev ob0) );

package Math::RiceMath::Cosmo::Sets;

use strict;
use warnings;
use FFI::Platypus::Buffer        qw(scalar_to_buffer);
use Math::RiceMath::Cosmo::Error ();
use Math::RiceMath::Cosmo::FFI   ();

sub _number_fields {
    my ($name) = @_;
    return map { ( double => "${name}_$_" ) } qw(value err_plus err_minus);
}

package Math::RiceMath::Cosmo::Sets::Values;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI record stays with its users.
use FFI::Platypus::Record;
record_layout_1(
    (   map {
            my $n = $_;
            map { ( double => "${n}_$_" ) } qw(value err_plus err_minus)
        } qw(h0 om0 ode0 ob_h2 oc_h2 n_s sigma8)
    ),
    ( map { ( double => $_ ) } qw(t_cmb0 n_eff sum_m_nu_ev ob0) )
);

package Math::RiceMath::Cosmo::Sets;            ## no critic (Modules::ProhibitMultiplePackages) -- Restore namespace.

my @numbers = qw(h0 om0 ode0 ob_h2 oc_h2 n_s sigma8);
my @scalars = qw(t_cmb0 n_eff sum_m_nu_ev ob0);

# The functions that take a text key first, with their input names.
my @keyed = (
    [ halo_concentration => [ 'mass_msun_per_h', 'z' ] ],
    [ halo_multiplicity  => [ 'sigma',           'z' ] ],
);

# The observer functions of the double model only, with their input names. They have no _f32 form.
my @observers = (
    [ luminosity_erg_s      => [ 'z', 'flux_erg_s_cm2' ] ],
    [ flux_erg_s_cm2        => [ 'z', 'luminosity_erg_s' ] ],
    [ band_luminosity_erg_s => [ 'z', 'flux_erg_s_cm2', 'photon_index' ] ],
);

sub _throw_if {
    my ( $code, $detail ) = @_;
    Math::RiceMath::Cosmo::Error->from_detail($detail)->throw if $code;
    return;
}

sub _function {
    my ( $name, $types ) = @_;
    return Math::RiceMath::Cosmo::FFI::library()
        ->function( $name, [ @{$types}, 'record(Math::RiceMath::Cosmo::FFI::Detail)*' ], 'sint32' );
}

# A function of a text key and numbers.
sub _keyed {
    my ( $c_name, $count, $number ) = @_;
    my $fn = _function( $c_name, [ 'string', ($number) x $count, "$number*" ] );
    return sub {
        my ( $key, @input ) = @_;
        my $out = 0;
        my $d   = Math::RiceMath::Cosmo::FFI::Detail->new;
        _throw_if( $fn->call( $key, @input, \$out, $d ), $d );
        return $out;
    };
}

# A function of a model and numbers, in double precision.
sub _observer {
    my ( $c_name, $count ) = @_;
    my $fn = _function( $c_name,
        [ 'record(Math::RiceMath::Cosmo::FFI::Params)*', ('double') x $count, 'double*' ] );
    return sub {
        my ( $c, @input ) = @_;
        my $p   = Math::RiceMath::Cosmo::FFI::Params->new( %{$c} );
        my $out = 0;
        my $d   = Math::RiceMath::Cosmo::FFI::Detail->new;
        _throw_if( $fn->call( $p, @input, \$out, $d ), $d );
        return $out;
    };
}

# The keys of the named parameter sets, newest paper first.
sub cosmology_set_keys {
    my $lib   = Math::RiceMath::Cosmo::FFI::library();
    my $count = $lib->function( rm_cosmo_set_count => [] => 'size_t' )->call;
    my $key   = $lib->function( rm_cosmo_set_key => [ 'size_t', 'opaque', 'size_t' ] => 'sint32' );
    my @keys;
    for my $index ( 0 .. $count - 1 ) {
        my $buffer = "\0" x 128;
        my ( $pointer, $size ) = scalar_to_buffer($buffer);
        $key->call( $index, $pointer, $size );
        $buffer =~ s/\0.*\z//sx;
        push @keys, $buffer;
    }
    return @keys;
}

# The values of one set: [value, err_plus, err_minus] per number, undef where a value is absent.
sub cosmology_set {
    my ($key) = @_;
    my $fn = _function(
        rm_cosmo_set_values_of => [ 'string', 'record(Math::RiceMath::Cosmo::Sets::Values)*' ] );
    my $out = Math::RiceMath::Cosmo::Sets::Values->new;
    my $d   = Math::RiceMath::Cosmo::FFI::Detail->new;
    _throw_if( $fn->call( $key, $out, $d ), $d );
    my %data = ( key => $key );
    for my $n (@numbers) {
        my @v = map { $out->${ \ "${n}_$_" } } qw(value err_plus err_minus);
        $data{$n} = $v[0] == $v[0] ? \@v : undef;
    }
    for my $n (@scalars) {
        my $v = $out->$n;
        $data{$n} = $v == $v ? $v : undef;
    }
    return \%data;
}

# The flat Lambda model of a set, as the plain record that every function takes.
sub cosmology_from_set {
    my ( $key, $use_radiation ) = @_;
    $use_radiation = 1 if !defined $use_radiation;
    my $fn = _function( rm_cosmo_set_params =>
            [ 'string', 'sint32', 'record(Math::RiceMath::Cosmo::FFI::Params)*' ] );
    my $out = Math::RiceMath::Cosmo::FFI::Params->new;
    my $d   = Math::RiceMath::Cosmo::FFI::Detail->new;
    _throw_if( $fn->call( $key, $use_radiation ? 1 : 0, $out, $d ), $d );
    return { map { $_ => $out->$_ } qw(h0 om0 ode0 t_cmb0 n_eff w0 wa kind dark_energy) };
}

# Install the functions in a package; return the names for its export list.
sub install {
    my ($package) = @_;
    my @names;
    my %define;
    for my $row (@keyed) {
        my ( $name, $args ) = @{$row};
        for my $single ( 0, 1 ) {
            my $suffix = $single ? '_f32' : q{};
            my $call;
            $define{ $name . $suffix } = sub {
                $call //= _keyed( "rm_cosmo_$name$suffix", scalar @{$args},
                    $single ? 'float' : 'double' );
                return $call->(@_);
            };
        }
    }
    for my $row (@observers) {
        my ( $name, $args ) = @{$row};
        my $call;
        $define{$name} = sub {
            $call //= _observer( "rm_cosmo_$name", scalar @{$args} );
            return $call->(@_);
        };
    }
    $define{cosmology_set_keys} = \&cosmology_set_keys;
    $define{cosmology_set}      = \&cosmology_set;
    $define{cosmology_from_set} = \&cosmology_from_set;
    for my $name ( sort keys %define ) {
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public table.
        *{ $package . '::' . $name } = $define{$name};
        push @names, $name;
    }
    return @names;
}

1;

__END__
=head1 NAME

Math::RiceMath::Cosmo::Sets - Named parameter sets, halo relations by key and luminosity functions

=head1 DESCRIPTION

This module is for internal use.
It installs the functions that take a text key, the luminosity functions and the named parameter sets into L<Math::RiceMath::Cosmo>.
Use those functions from L<Math::RiceMath::Cosmo>.

=head1 SEE ALSO

L<Math::RiceMath::Cosmo>

=cut
