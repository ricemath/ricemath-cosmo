package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Cosmo ();

my @models = (
    { h0 => 70, om0 => 0.3 },
    {   h0          => 70,
        om0         => 0.4,
        ode0        => 0.5,
        kind        => 1,
        t_cmb0      => 2.725,
        n_eff       => 3.046,
        dark_energy => 2,
        w0          => -0.9,
        wa          => 0.2
    },
);

# The inputs after the model: two valid sets for each function.
my %inputs = (
    ( map { ( $_ => [ [0.5], [2] ] ) } qw(distance_modulus proper_kpc_per_arcmin
            comoving_kpc_per_arcmin lookback_time age transverse_comoving_distance
            particle_horizon comoving_volume differential_comoving_volume) ),
    ( map { ( $_ => [ [], [] ] ) } qw(hubble_time hubble_distance) ),
    redshift_at_lookback_time          => [ [3], [8] ],
    redshift_at_age                    => [ [5], [10] ],
    comoving_distance_between          => [ [ 0.1, 0.5 ], [ 0.5, 2 ] ],
    angular_diameter_distance_between  => [ [ 0.1, 0.5 ], [ 0.5, 2 ] ],
    comoving_volume_between            => [ [ 0.1, 0.5 ], [ 0.5, 2 ] ],
    sound_horizon                      => [ [ 0.049, 1100 ], [ 0.049, 1060 ] ],
);

# Given two models, when each precision runs, then match the bits of the Rust core.
# The bits come from one run of the Rust core functions over the C library, which
# adds no arithmetic (the replay tests of the C crate prove it); f32 is packed with 'f'.
my @reference = split /\s+/x, do { local $/ = undef; <DATA> };
my %seen;
while (@reference) {
    my ( $name, @bits ) = splice @reference, 0, 5;
    $seen{$name} = 1;
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single ? '_f32' : q{} );
        for my $i ( 0, 1 ) {
            my $v        = Math::RiceMath::Cosmo->can($public)->( $models[$i], @{ $inputs{$name}[$i] } );
            my $expected = pack 'H*', $bits[ 2 * $single + $i ];
            is( pack( $single ? 'f>' : 'd>', $v ), $expected, "$public input $i Rust bits" );
        }
    }
}
is( [ sort keys %seen ], [ sort keys %inputs ], 'every function of part 3 has a reference' );

# Given an invalid input in each module, when called, then preserve the C detail.
my %bad = (
    distance_modulus    => [ -1 ],
    lookback_time       => [ -1 ],
    redshift_at_age     => [ -1 ],
    particle_horizon    => [ -1 ],
    comoving_volume     => [ -1 ],
);
for my $name ( sort keys %bad ) {
    for my $single ( 0, 1 ) {
        my $suffix       = $single ? '_f32' : q{};
        my $params_class = 'Math::RiceMath::Cosmo::FFI::Params' . ( $single ? '32' : q{} );
        my $detail       = 'Math::RiceMath::Cosmo::FFI::Detail';
        my $number       = $single ? 'float' : 'double';
        my $c            = $models[0];
        my $d            = $detail->new;
        my $out          = 0;
        my $fn = Math::RiceMath::Cosmo::FFI::library()->function( 'rm_cosmo_' . $name . $suffix,
            [ "record($params_class)*", $number, "$number*", "record($detail)*" ], 'sint32' );
        my $code = $fn->call( $params_class->new( %{$c} ), @{ $bad{$name} }, \$out, $d );
        my ( $field, $reason ) = map {s/\0.*\z//srx} ( $d->field, $d->reason );
        my $e = dies { Math::RiceMath::Cosmo->can( $name . $suffix )->( $c, @{ $bad{$name} } ) };
        isa_ok( $e, ['Math::RiceMath::Cosmo::Error::InvalidInput'] );
        is( [ $e->status, $e->kind, $e->kind_name,   $e->position, $e->field, $e->reason ],
            [ $code,      1,        'invalid_input', 1,            $field,    $reason ],
            "$name$suffix detail"
        );
    }
}

open my $pod, '<', 'perl/lib/Math/RiceMath/Cosmo.pm' or croak "POD: $!";
my $text = do { local $/ = undef; <$pod> };
$text =~ s/.*__END__//sx;
close $pod;
for my $name (@Math::RiceMath::Cosmo::EXPORT_OK) {
    like( $text, qr/\b\Q$name\E\(/x, "$name has POD" );
}
done_testing;

1;

__DATA__
