package Math::RiceMath::Cosmo::Measured;

use strict;
use warnings;
use Carp                         qw(carp);
use Scalar::Util                 qw(blessed looks_like_number);
use Math::RiceMath::Cosmo::Error ();
use Math::RiceMath::Cosmo::FFI   ();

my @model_fields = qw(h0 om0 ode0 t_cmb0 n_eff w0 wa);
my $error        = 'Math::RiceMath::Cosmo::Error';
my %bound;

# Throw an InvalidInput error for the input named $name.
sub _invalid {
    my ( $name, $reason ) = @_;
    return $error->raise( 1, $name, $reason );
}

# One input as a pair (value, std_dev): a number is exact, a plain record carries a deviation.
sub _pair {
    my ( $x, $name ) = @_;
    return ( 0,  0 ) unless defined $x;
    return ( $x, 0 ) unless ref $x;
    _invalid( $name,
        'an uncertain result loses its correlations; pass { value, std_dev } and a correlation matrix'
        )
        if blessed($x)
        || ref $x ne 'HASH'
        || exists $x->{gradient}
        || exists $x->{correlations}
        || exists $x->{warnings};
    my ( $value, $s ) = @{$x}{qw(value std_dev)};
    _invalid( $name, 'value must be a number' )
        if !( defined $value && looks_like_number($value) );
    $error->raise( 7, 'std_dev', "std_dev of $name is negative, infinite or NaN" )
        if !( defined $s && looks_like_number($s) && $s == $s && $s >= 0 && $s < 9**9**9 );
    return ( $value, $s );
}

# The optional last argument { correlation => [[...], ...] } as a flat list, or undef.
sub _matrix {
    my ( $options, $n ) = @_;
    return unless defined $options;
    my $m = ref $options eq 'HASH' ? $options->{correlation} : undef;
    $error->raise( 8, 'correlation', "must be a $n by $n array of numbers" )
        if ref $m ne 'ARRAY'
        || exists $options->{value}
        || @{$m} != $n
        || grep {
               ref $_ ne 'ARRAY'
            || @{$_} != $n
            || grep { !looks_like_number($_) }
            @{$_}
        } @{$m};
    return [ map { @{$_} } @{$m} ];
}

# The measured call. $info holds name, c_name, args, plain and single of the public function.
sub call {
    my ( $info,  @given ) = @_;
    my ( $model, @input ) = $info->{plain} ? ( undef, @given ) : @given;
    my @names = @{ $info->{args} };
    my $options;
    $options = pop @input                             if @input == @names + 1;
    _invalid( $info->{name}, 'wrong argument count' ) if @input != @names;
    my ( @value, @std_dev, %nominal, @all_names );
    if ( !$info->{plain} ) {
        _invalid( 'params', 'the model must be a hash reference' ) unless ref $model eq 'HASH';
        %nominal = %{$model};
        my ( $kind, $dark ) = map { $model->{$_} // 0 } qw(kind dark_energy);
        for my $field (@model_fields) {
            my ( $v, $s ) = _pair( $model->{$field}, $field );
            ( $v, $s ) = ( 0, 0 )
                if ( $field eq 'ode0' && !$kind )
                || ( $field eq 'w0' && !$dark )
                || ( $field eq 'wa' && $dark != 2 );
            $nominal{$field} = $v;
            push @value,   $v;
            push @std_dev, $s;
        }
        @all_names = @model_fields;
    }
    for my $i ( 0 .. $#names ) {
        my ( $v, $s ) = _pair( $input[$i], $names[$i] );
        push @value,   $v;
        push @std_dev, $s;
    }
    push @all_names, @names;
    my $matrix = _matrix( $options, scalar @value );
    my $key    = $info->{c_name} . ( $info->{single} ? '_f32' : q{} );
    $bound{$key}
        //= Math::RiceMath::Cosmo::FFI::measured_binding(
        $info->{c_name} . '_propagate' . ( $info->{single} ? '_f32' : q{} ),
        $info->{single}, $info->{plain} );
    my ( $v, $s, $note, $gradient ) = $bound{$key}->( \%nominal, \@value, \@std_dev, $matrix );
    my @warnings;
    if ( $note & 255 ) {
        my $at = $note >> 8;
        push @warnings, { kind => 'near_limit', input => $at ? $all_names[ $at - 1 ] // q{} : q{} };
    }
    for my $w (@warnings) {
        carp "$w->{kind}: $w->{input}";
    }
    return { value => $v, std_dev => $s, gradient => $gradient, warnings => \@warnings };
}

1;

__END__

=head1 NAME

Math::RiceMath::Cosmo::Measured - Internal measured inputs for Math::RiceMath::Cosmo

=head1 DESCRIPTION

A public function calls this module only when an argument is a reference.
It reads C<{ value =E<gt> ..., std_dev =E<gt> ... }> records, calls the C propagation function and returns
C<{ value, std_dev, gradient, warnings }>.

=cut
