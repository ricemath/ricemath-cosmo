package Math::RiceMath::Cosmo::Settings;

use strict;
use warnings;
use Carp                         qw(croak);
use FFI::Platypus::Buffer        qw(scalar_to_buffer);
use Math::RiceMath::Cosmo::FFI   ();
use Math::RiceMath::Cosmo::Error ();

package Math::RiceMath::Cosmo::Settings::Info;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI record stays with its user.
use FFI::Platypus::Record;
record_layout_1(
    sint32        => 'has_default',
    double        => 'default_value',
    double        => 'min',
    double        => 'max',
    sint32        => 'min_open',
    'string(48)'  => 'key',
    'string(32)'  => 'unit',
    'string(64)'  => 'default_name',
    'string(160)' => 'citation',
    'string(64)'  => 'locator',
    'string(192)' => 'text'
);

package Math::RiceMath::Cosmo::Settings;    ## no critic (Modules::ProhibitMultiplePackages) -- Restore the namespace.

my $detail = 'Math::RiceMath::Cosmo::FFI::Detail';
my %with   = (
    comoving_distance         => 1,
    luminosity_distance       => 1,
    angular_diameter_distance => 1,
    distance_modulus          => 1,
    lookback_time             => 1,
    age                       => 1,
    proper_kpc_per_arcsec     => 1,
    luminosity_erg_s          => 2,
    halo_radius_kpc           => 2,
    halo_mass_msun            => 2,
    halo_concentration        => 2,
    halo_multiplicity         => 2,
);
my @selects = qw(parameters halo_reference concentration_relation multiplicity_function);
my %cache;
my @keys;

sub _fn {
    my ( $name, @types ) = @_;
    return $cache{$name} //= Math::RiceMath::Cosmo::FFI::library()
        ->function( 'rm_cosmo_settings_' . $name, [ @types, "record($detail)*" ], 'sint32' );
}

# Throw the error of the library with the line and the key of the config text.
sub _fail {
    my ( $d, $key, $text ) = @_;
    my $error = Math::RiceMath::Cosmo::Error->from_detail($d);
    $error->{key} = length $error->{field} ? $error->{field} : $key;
    if ( $d->set & 4 ) {
        @{$error}{qw(line start end)} = ( $d->index, $d->expected, $d->found );
        if ( defined $text && $d->found > $d->expected && length($text) >= $d->found ) {
            $error->{key} = substr $text, $d->expected, $d->found - $d->expected;
        }
        $error->{message} .= " (key $error->{key}, line $error->{line})";
    }
    return $error->throw;
}

# Call a settings function; $args are the Perl values after the block.
sub _call {    ## no critic (Subroutines::ProhibitManyArgs) -- One private helper with a fixed shape.
    my ( $self, $name, $types, $args, $key, $text ) = @_;
    my $d    = $detail->new;
    my $code = _fn( $name, 'opaque', @{$types} )->call( $self->_pointer, @{$args}, $d );
    _fail( $d, $key // q{}, $text ) if $code;
    return;
}

sub _pointer {
    my ($self) = @_;
    my ($p)    = scalar_to_buffer( ${ $self->{block} } );
    my $align  = _size_of('align');
    return ( $p + $align - 1 ) & ~( $align - 1 );
}

sub _size_of {
    my ($what) = @_;
    my %name = ( size => 'size', align => 'align', info_count => 'info_count' );
    return $cache{ 'size_' . $what }
        //= Math::RiceMath::Cosmo::FFI::library()
        ->function( 'rm_cosmo_settings_' . $name{$what}, [], 'size_t' )
        ->call;
}

sub new {
    my ($class) = @_;
    my $bytes   = _size_of('size') + _size_of('align');
    my $block   = "\0" x $bytes;
    my $self    = bless { block => \$block, source => {} }, $class;
    $self->_call( 'default', [], [] );
    return $self;
}

# The number of numeric and named keys, including standard deviations.
sub info_count { return _size_of('info_count') }

# Return the checked parameter record in the hash form accepted by the public API.
sub cosmology {
    my ($self) = @_;
    my $out = Math::RiceMath::Cosmo::FFI::Params->new;
    $self->_call( 'cosmology', ['record(Math::RiceMath::Cosmo::FFI::Params)*'], [$out] );
    return { map { $_ => $out->$_ } qw(h0 om0 ode0 t_cmb0 n_eff w0 wa kind dark_energy) };
}

sub copy {
    my ($self) = @_;
    my $new    = ref($self)->new;
    my $size   = _size_of('size');
    my $from   = $self->_pointer - ( scalar_to_buffer( ${ $self->{block} } ) )[0];
    my $to     = $new->_pointer - ( scalar_to_buffer( ${ $new->{block} } ) )[0];
    substr( ${ $new->{block} }, $to, $size, substr( ${ $self->{block} }, $from, $size ) );
    $new->{source} = { %{ $self->{source} } };
    return $new;
}

# Fixed text fields come with trailing spaces or NUL bytes.
sub _trim {
    my ($text) = @_;
    $text =~ s/[\0\s]+\z//sx;
    return $text;
}

sub _keys {
    my ($self) = @_;
    return @keys if @keys;
    my $count = $self->info_count;
    for my $i ( 0 .. $count - 1 ) {
        push @keys, _trim( $self->_info($i)->key );
    }
    return @keys;
}

sub _info {
    my ( $self, $i ) = @_;
    my $info = Math::RiceMath::Cosmo::Settings::Info->new;
    my $d    = $detail->new;
    my $code
        = Math::RiceMath::Cosmo::FFI::library()
        ->function( 'rm_cosmo_settings_info',
        [ 'size_t', 'record(Math::RiceMath::Cosmo::Settings::Info)*', "record($detail)*" ],
        'sint32' )
        ->call( $i, $info, $d );
    _fail( $d, q{} ) if $code;
    return $info;
}

sub _try_get {
    my ( $self, $key ) = @_;
    my $out = 0.0;
    my $d   = $detail->new;
    my $code
        = _fn( 'get', 'opaque', 'string', 'double*' )->call( $self->_pointer, $key, \$out, $d );
    return $code ? undef : $out;
}

sub _selects {
    my ($self) = @_;
    my $text = $self->yaml;
    my %found;
    if ( my ($ref) = $text =~ /^[ ]{2}halo_reference:[ ](\S+)/mx ) { $found{halo_reference} = $ref }
    for my $b (qw(parameters concentration_relation multiplicity_function)) {
        if ( my ($choice) = $text =~ /^[ ]{2}\Q$b\E:[^\n]*\n[ ]{4}set:[ ](\S+)/mx ) {
            $found{$b} = $choice;
        }
    }
    return \%found;
}

sub _snapshot {
    my ($self) = @_;
    my %snap = %{ $self->_selects };
    for my $k ( $self->_keys ) {
        next if grep { $_ eq $k } @selects;
        for my $suffix ( q{}, '_sd' ) {
            my $v = $self->_try_get( $k . $suffix );
            $snap{ $k . $suffix } = $v if defined $v;
        }
    }
    return \%snap;
}

sub _change {
    my ( $self, $label, $code ) = @_;
    my $before = $self->_snapshot;
    my @result = $code->();
    my $after  = $self->_snapshot;
    for my $k ( keys %{$after} ) {
        $self->{source}{$k} = $label if ( $before->{$k} // q{} ) ne $after->{$k};
    }
    return wantarray ? @result : $result[0];
}

sub get {
    my ( $self, $key ) = @_;
    return $self->_selects->{$key} if grep { $_ eq $key } @selects;
    my $out = 0.0;
    $self->_call( 'get', [ 'string', 'double*' ], [ $key, \$out ], $key );
    return $out;
}

sub set {    ## no critic (NamingConventions::ProhibitAmbiguousNames) -- The public name of the setter.
    my ( $self, $key, $value, $sd ) = @_;
    $self->_change(
        'program',
        sub {
            return defined $sd
                ? $self->_call(
                'set_with_sd',
                [ 'string', 'double', 'double' ],
                [ $key,     $value,   $sd ], $key
                )
                : $self->_call( 'set', [ 'string', 'double' ], [ $key, $value ], $key );
        }
    );
    return $self;
}

sub set_named {
    my ( $self, $key, $name ) = @_;
    $self->_change( 'program',
        sub { $self->_call( 'set_named', [ 'string', 'string' ], [ $key, $name ], $key ) } );
    return $self;
}

sub _apply {
    my ( $self, $fn, $text, $source ) = @_;
    my $n = 0;
    $self->_change( $source // 'program',
        sub { $self->_call( $fn, [ 'string', 'size_t*' ], [ $text, \$n ], q{}, $text ) } );
    return $n;
}

sub apply_yaml     { my ( $s, $t, $src ) = @_; return $s->_apply( 'apply_yaml',     $t, $src ) }
sub apply_env_text { my ( $s, $t, $src ) = @_; return $s->_apply( 'apply_env_text', $t, $src ) }

sub apply_env_var {
    my ( $self, $name, $value, $source ) = @_;
    my $used = 0;
    $self->_change(
        $source // 'env',
        sub {
            $self->_call(
                'apply_env_var',
                [ 'string', 'string', 'sint32*' ],
                [ $name,    $value,   \$used ], $name
            );
        }
    );
    return $used ? 1 : 0;
}

sub _read {
    my ( $self, $path ) = @_;
    open my $fh, '<:encoding(UTF-8)', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "$path: $!";
    my $name  = ( $path =~ m{([^/\\]*)\z}x )[0];
    my $label = "file:$path";
    return $name =~ /\.env\z|\A\.env/x
        ? $self->apply_env_text( $text, $label )
        : $self->apply_yaml( $text, $label );
}

sub from_file {
    my ( $class, $path ) = @_;
    my $self = $class->new;
    $self->_read($path);
    return $self;
}

sub from_env {
    my ( $class, $env ) = @_;
    $env //= \%ENV;
    my $self = $class->new;
    my $path = $env->{RICEMATH_CONFIG};
    $self->_read($path) if defined $path && length $path;
    for my $name ( sort keys %{$env} ) {
        next if $name !~ /\ARICEMATH_COSMO_/x || $name eq 'RICEMATH_COSMO_LIB';
        $self->apply_env_var( $name, $env->{$name}, 'env' );
    }
    return $self;
}

sub yaml {
    my ($self) = @_;
    my $cap    = 16384;
    my $buffer = "\0" x $cap;
    my $needed = 0;
    my ($p)    = scalar_to_buffer($buffer);
    my $d      = $detail->new;
    my $code   = _fn( 'yaml', 'opaque', 'opaque', 'size_t', 'size_t*' )
        ->call( $self->_pointer, $p, $cap, \$needed, $d );
    _fail( $d, q{} ) if $code;
    $buffer =~ s/\0.*\z//sx;
    return $buffer;
}

sub fingerprint {
    my ($self) = @_;
    my $out = 0;
    $self->_call( 'fingerprint', ['uint64*'], [ \$out ] );
    return sprintf '%016x', $out;
}

sub validate {
    my ($self) = @_;
    $self->_call( 'validate', [], [] );
    return 1;
}

sub describe {
    my ($self) = @_;
    my %out;
    my $sel = $self->_selects;
    my @all = $self->_keys;
    for my $i ( 0 .. $#all ) {
        my $k = $all[$i];
        next if $k =~ /_sd\z/x;
        my $info      = $self->_info($i);
        my $src       = $self->{source}{$k} // $self->{source}{ $k . '_sd' } // 'default';
        my $is_select = grep { $_ eq $k } @selects;
        $out{$k} = {
            value    => $is_select ? $sel->{$k} : $self->_try_get($k),
            std_dev  => $is_select ? undef      : $self->_try_get( $k . '_sd' ),
            unit     => _trim( $info->unit ),
            citation => _trim( $info->citation ),
            locator  => _trim( $info->locator ),
            source   => $src,
        };
    }
    return \%out;
}

# A function with the settings in place of the model: call( 'age', 1.0 ).
sub call {
    my ( $self, $name, @numbers ) = @_;
    my $count = $with{$name} // croak "no settings form of $name";
    croak "$name takes $count numbers" if @numbers != $count;
    my $out = 0.0;
    $self->_call( $name, [ ('double') x $count, 'double*' ], [ @numbers, \$out ], $name );
    return $out;
}

sub with_names {
    my @names = sort keys %with;
    return @names;
}

1;

__END__

=head1 NAME

Math::RiceMath::Cosmo::Settings - The settings record: values, ricemath.yml and .env text, the environment

=head1 SYNOPSIS

    my $s = Math::RiceMath::Cosmo::Settings->from_env;
    $s->set( 'w0', -0.9 );
    my $d = $s->call( 'comoving_distance', 1.0 );
    print $s->yaml, $s->fingerprint;

=head1 DESCRIPTION

The order of the sources, last wins: defaults, the file named by C<RICEMATH_CONFIG>, the
variables C<RICEMATH_COSMO_*>, the program (C<set>), the argument C<< settings => $s >>.
No folder is searched. Perl reads the file and the environment; the C parser reads the text.
A config error is a C<Math::RiceMath::Cosmo::Error::InvalidInput> with C<line>, C<key>,
C<start> and C<end>.

=head1 METHODS

C<new>, C<copy>, C<from_file>, C<from_env>, C<get>, C<set>, C<set_named>, C<apply_yaml>,
C<apply_env_text>, C<apply_env_var>, C<yaml>, C<fingerprint>, C<validate>, C<describe> and
C<call>, C<cosmology> and C<info_count>.

C<cosmology> returns a new parameter hash for the ordinary model functions. The
C<ode0> input is zero because settings select a flat model, whose dark energy
density is derived. Radiation and the dark energy kind follow the settings.
C<info_count> returns the number of metadata keys, including standard deviations;
it can be called on the class or an instance.

=cut
