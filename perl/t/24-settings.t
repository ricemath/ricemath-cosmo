package main;

use strict;
use warnings;
use Carp       qw(croak);
use File::Temp qw(tempfile);
use Test2::V0;
use Math::RiceMath::Cosmo           qw(comoving_distance age);
use Math::RiceMath::Cosmo::Settings ();

# Given the settings record, test the config cases, the order of the sources and settings =>.
my $yaml
    = "cosmo:\n  parameters: planck2018_ttteee_lowe_lensing_bao\n"
    . "  parameters.h0: 70\n  parameters.h0_sd: 1.2\n"
    . "  include_radiation: 0\n  halo_reference: 'mean'\n";
my $class = 'Math::RiceMath::Cosmo::Settings';

# Scenario: default settings carry the cited defaults.
my $s = $class->new;
is( [ map { $s->get($_) } qw(parameters.h0 parameters.h0_sd w0 halo_overdensity) ],
    [ 67.36, 0.54, -1, 200 ], 'defaults' );
is( $s->get('parameters'), 'planck2018_ttteee_lowe_lensing', 'default set' );
ok( $s->validate, 'valid' );
is( $s->describe->{'parameters.h0'}{source}, 'default', 'source default' );

# Scenario: yaml forms, error line and key, a failed apply changes nothing.
is( $s->apply_yaml($yaml), 5, 'five lines applied' );
is( [ map { $s->get($_) } qw(parameters.h0 parameters.h0_sd parameters.om0) ],
    [ 70, 1.2, 0.3111 ], 'values' );
is( $s->get('halo_reference'),               'mean',    'select' );
is( $s->describe->{'parameters.h0'}{source}, 'program', 'source program' );
my $before = $s->fingerprint;
my $text   = "cosmo:\n  halo_overdensti: 5\n";
my $e      = dies { $s->apply_yaml($text) };
isa_ok( $e, ['Math::RiceMath::Cosmo::Error::InvalidInput'], 'error type' );
is( [ $e->line, $e->key,           substr( $text, $e->start, $e->end - $e->start ) ],
    [ 2,        'halo_overdensti', 'halo_overdensti' ],
    'line and key'
);
like( "$e", qr/line[ ]2/x, 'message has the line' );
is( $s->fingerprint, $before, 'nothing changed' );
my $t2 = $class->new;
$t2->apply_yaml( $s->yaml );
is( $t2->fingerprint,                  $s->fingerprint, 'written text round trip' );
is( $class->new->apply_yaml("a: 1\n"), 0,               'no cosmo line' );
is( $class->new->apply_yaml(q{}),      0,               'empty text' );

# Scenario: env text, variable, file, set_named.
my $n = $class->new;
is( $n->apply_env_text("RICEMATH_COSMO_W0=-0.9\nOTHER=1\n"),        1,   'env text' );
is( $n->get('w0'),                                                 -0.9, 'w0' );
is( $n->apply_env_var( 'HOME', 'x' ),                               0,   'not a key variable' );
is( $n->apply_env_var( 'RICEMATH_COSMO_HALO_OVERDENSITY', '500' ),  1,   'variable' );
is( $n->get('halo_overdensity'),                                    500, 'overdensity' );
my ( $fh, $file ) = tempfile( SUFFIX => '.yml', UNLINK => 1 );
print {$fh} $yaml;
close $fh or croak "close: $!";
my $g = $class->from_file($file);
is( $g->get('parameters.h0'),                70,           'from file' );
is( $g->describe->{'parameters.h0'}{source}, "file:$file", 'source file' );
$n->set_named( 'parameters', 'planck2018_ttteee_lowe_lensing_bao' );
is( $n->get('parameters'), 'planck2018_ttteee_lowe_lensing_bao', 'set_named' );
ok( dies { $n->set( 'no_such_key', 1 ) }, 'unknown key' );
my $c = $n->copy;
is( $c->fingerprint, $n->fingerprint, 'copy' );

# Scenario: the order of the sources.
my ( $fh2, $cfg ) = tempfile( SUFFIX => '.yml', UNLINK => 1 );
print {$fh2} "cosmo:\n  w0: -0.9\n  wa: 0.1\n";
close $fh2 or croak "close: $!";
my $w = sub {
    [ map { $_[0]->get($_) } qw(w0 wa halo_overdensity) ]
};
is( $w->( $class->from_env( {} ) ),                          [ -1,   0,   200 ], 'defaults only' );
is( $w->( $class->from_env( { RICEMATH_CONFIG => $cfg } ) ), [ -0.9, 0.1, 200 ], 'file' );
my $both = $class->from_env( { RICEMATH_CONFIG => $cfg, RICEMATH_COSMO_W0 => '-0.8' } );
is( $w->($both), [ -0.8, 0.1, 200 ], 'variable after file' );
$both->set( 'w0', -0.7 );
is( $both->get('w0'), -0.7, 'program after variable' );
ok( dies { $class->from_env( { RICEMATH_CONFIG => "$cfg.missing" } ) },
    'missing file is an error' );

# Scenario: settings => gives the result of the model call; no argument keeps the bits.
my $m = $class->new;
$m->set( 'parameters.h0',     70 );
$m->set( 'parameters.om0',    0.3 );
$m->set( 'include_radiation', 0 );
my $model = {
    kind        => 0,
    dark_energy => 0,
    h0          => 70,
    om0         => 0.3,
    ode0        => 0.7,
    t_cmb0      => 0,
    n_eff       => 0,
    w0          => -1,
    wa          => 0
};
my $flat = comoving_distance( $model, 1 );
ok( abs( comoving_distance( 1, settings => $m ) - $flat ) < 1e-9 * $flat, 'settings = model' );
my $lo = $class->new;
$lo->set( 'w0', -0.6 );
isnt(
    comoving_distance( 1, settings => $lo ),
    comoving_distance( 1, settings => $class->new ),
    'changed setting'
);
ok( dies { comoving_distance( -1, settings => $m ) }, 'bad redshift' );
is( age( $model, 1 ), age( $model, 1 ), 'plain call' );

done_testing;

1;
