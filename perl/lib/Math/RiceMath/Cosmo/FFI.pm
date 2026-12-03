package Math::RiceMath::Cosmo::FFI;

use strict;
use warnings;
use FFI::Platypus 2.00;
use File::Basename               qw(dirname);
use File::Spec                   ();
use Math::RiceMath::Cosmo::Error ();

{

    package Math::RiceMath::Cosmo::FFI::Params;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records stay with the loader.
    use FFI::Platypus::Record;
    record_layout_1(
        ( map { ( double => $_ ) } qw(h0 om0 ode0 t_cmb0 n_eff w0 wa) ),
        sint32 => 'kind',
        sint32 => 'dark_energy'
    );
}
{

    package Math::RiceMath::Cosmo::FFI::Params32;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records stay with the loader.
    use FFI::Platypus::Record;
    record_layout_1(
        ( map { ( float => $_ ) } qw(h0 om0 ode0 t_cmb0 n_eff w0 wa) ),
        sint32 => 'kind',
        sint32 => 'dark_energy'
    );
}
{

    package Math::RiceMath::Cosmo::FFI::Values;      ## no critic (Modules::ProhibitMultiplePackages) -- ABI records stay with the loader.
    use FFI::Platypus::Record;
    record_layout_1( ( map { ( double => $_ ) } qw(h0 om0 ode0 ogamma0 onu0 or0 ok0) ),
        sint32 => 'flat' );
}
{

    package Math::RiceMath::Cosmo::FFI::Values32;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records stay with the loader.
    use FFI::Platypus::Record;
    record_layout_1( ( map { ( float => $_ ) } qw(h0 om0 ode0 ogamma0 onu0 or0 ok0) ),
        sint32 => 'flat' );
}
{

    package Math::RiceMath::Cosmo::FFI::Detail;      ## no critic (Modules::ProhibitMultiplePackages) -- ABI records stay with the loader.
    use FFI::Platypus::Record;
    record_layout_1(
        sint32 => 'code',
        uint32 => 'set',
        ( map { ( uint64 => $_ ) } qw(expected found index) ),
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
}

my $ffi;

sub library {
    return $ffi if $ffi;
    my $root   = File::Spec->rel2abs( File::Spec->catdir( dirname(__FILE__), ('..') x 5 ) );
    my $suffix = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default
        = File::Spec->catfile( $root, 'target', 'release', "libricemath_cosmo_capi.$suffix" );
    my $path = $ENV{RICEMATH_COSMO_LIB} // $default;
    if ( !-f $path ) {
        Math::RiceMath::Cosmo::Error::LibraryNotFound->throw(
            { message => "C library not found: RICEMATH_COSMO_LIB ($path); default $default" } );
    }
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

sub binding {
    my ( $name, $args, $single ) = @_;
    my $suffix = $single ? '32'    : q{};
    my $number = $single ? 'float' : 'double';
    my $params = __PACKAGE__ . '::Params' . $suffix;
    my $values = __PACKAGE__ . '::Values' . $suffix;
    my $detail = __PACKAGE__ . '::Detail';
    my $model  = $name =~ /_model(?:_f32)?$/x;
    my $output = $model ? "record($values)*" : "$number*";
    my $fn
        = library()
        ->function( $name,
        [ "record($params)*", ( map {$number} @{$args} ), $output, "record($detail)*" ], 'sint32' );
    return sub {
        my ( $c, @input ) = @_;
        my $p    = $params->new( %{$c} );
        my $d    = $detail->new;
        my $out  = $model ? $values->new : 0;
        my $code = $fn->call( $p, @input, $model ? $out : \$out, $d );
        Math::RiceMath::Cosmo::Error->from_detail($d)->throw if $code;
        return $model ? { map { $_ => $out->$_ } qw(h0 om0 ode0 ogamma0 onu0 or0 ok0 flat) } : $out;
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Cosmo::FFI - Internal FFI loader and C records

=head1 DESCRIPTION

Uses C<RICEMATH_COSMO_LIB>, otherwise the repository release shared library.
Records follow the public C header; each call owns its error detail.

=cut
