package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();
use Math::RiceMath::Cosmo;
BEGIN { Math::RiceMath::Cosmo->import(@Math::RiceMath::Cosmo::EXPORT_OK) }

# Given the plain Perl API and the measured API, when records are passed, then the same-name
# function returns value, std_dev and gradient as in tests/data/uncertain_reference.tsv.
# Scenarios: plain compatibility, reference agreement, input errors, limit warnings, seams, usage page.
my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $path = File::Spec->catfile( $root, 'tests', 'data', 'uncertain_reference.tsv' );
plan( skip_all => 'repository checkout required' ) if !-f $path;
my $started = time;
my %code    = ( lambda => 0, constant => 1, cpl => 2 );
my %by_name = map { $_ => \&{ 'Math::RiceMath::Cosmo::' . $_ } } @Math::RiceMath::Cosmo::EXPORT_OK;

sub close_to {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-9 * abs($want) + 1e-12;
}

open my $fh, '<', $path or croak "$path: $!";
my @rows = map { [ split /\t/x ] } grep { length && !/^\#/x } map { chomp; $_ } <$fh>;
close $fh or croak "$path: $!";

# Scenario: Perl reference agreement (model functions, every measured input at once).
my $checked = 0;
for my $r (@rows) {
    my ( $flat, $kind, $fn ) = @{$r}[ 0 .. 2 ];
    next if !$by_name{$fn} || $fn =~ /\A(?:transfer|drag|recomb|power|sigma8|amplitude)/x;
    my @n = @{$r}[ 3 .. 26 ];
    my ( @v, @s );
    @v = @n[ 0 .. 7 ];
    @s = @n[ 8 .. 15 ];
    my $want_std = $r->[27];
    my $rec      = sub { return { value => $v[ $_[0] ], std_dev => $s[ $_[0] ] } };
    my %model    = ( kind => $flat ? 0 : 1, dark_energy => $code{$kind} );
    @model{qw(h0 om0 ode0 t_cmb0 n_eff w0 wa)} = map { $rec->($_) } 0 .. 6;
    my %plain = %model;
    @plain{qw(h0 om0 ode0 t_cmb0 n_eff w0 wa)} = @v[ 0 .. 6 ];
    my $got   = $by_name{$fn}->( \%model, $rec->(7) );
    my $plain = $by_name{$fn}->( \%plain, $v[7] );
    is( pack( 'd', $got->{value} ), pack( 'd', $plain ), "$fn value bits" );
    ok( close_to( $got->{std_dev}, $want_std ) || abs( $got->{std_dev} - $want_std ) < 1e-14,
        "$fn std_dev" )
        or diag "$got->{std_dev} vs $want_std";
    is( scalar @{ $got->{gradient} }, 8, "$fn gradient length" );
    $checked++;
}
ok( $checked >= 20, "checked $checked reference rows" );

# Scenario: Plain Perl compatibility: numbers give numbers, errors are unchanged.
my $flat = { h0 => 70, om0 => 0.3 };
ok( !ref luminosity_distance( $flat, 1 ), 'plain call returns a number' );
isa_ok(
    dies { omega_matter( $flat, -1 ) },
    ['Math::RiceMath::Cosmo::Error::InvalidInput'],
    'plain error'
);
my $exact = age( $flat, { value => 1, std_dev => 0 } );
is( pack( 'd', $exact->{value} ), pack( 'd', age( $flat, 1 ) ), 'exact record: plain bits' );
is( $exact->{std_dev},            0,                            'exact record: zero deviation' );
my $mixed = luminosity_distance( $flat, { value => 1, std_dev => 0.01 } );
ok( $mixed->{std_dev} > 0 && $mixed->{gradient}[7] > 0, 'mixed number and record' );
my $single = luminosity_distance_f32( $flat, { value => 1, std_dev => 0.01 } );
ok( abs( $single->{value} - $mixed->{value} ) < 0.01 * $mixed->{value}, 'f32 variant' );
my $no_model = transfer_eh98( { value => 0.1, std_dev => 0.001 }, 0.3, 0.05, 0.7, 2.725 );
is( scalar @{ $no_model->{gradient} }, 5, 'a function without a model has one slot per argument' );
my $time = hubble_time( { h0 => { value => 70, std_dev => 1 }, om0 => 0.3 } );
ok( $time->{std_dev} > 0, 'a record in the model alone' );

# Scenario: Perl input errors.
for my $bad ( -1, 9**9**9, 9**9**9 - 9**9**9 ) {
    my $e = dies { omega_matter( $flat, { value => 1, std_dev => $bad } ) };
    isa_ok( $e, ['Math::RiceMath::Cosmo::Error::BadStdDev'], "bad std_dev $bad" );
    is( $e->field, 'std_dev', 'the error names std_dev' );
}
my $first  = omega_matter( $flat, { value => 1, std_dev => 0.1 } );
my $object = bless { value => 1, std_dev => 0.1 }, 'Math::RiceMath::Uncertain';
like( dies { omega_matter( $flat, $object ) }, qr/correlations/x,
    'an Uncertain object is refused' );
like( dies { omega_matter( $flat, $first ) }, qr/correlations/x, 'a result is refused' );
isa_ok(
    dies { omega_matter( $flat, { value => -1, std_dev => 0.1 } ) },
    ['Math::RiceMath::Cosmo::Error::InvalidInput'],
    'a nominal value out of range keeps the core error'
);
isa_ok(
    dies { omega_matter( $flat, { value => 1, std_dev => 0.1 }, { correlation => [ [1] ] } ) },
    ['Math::RiceMath::Cosmo::Error::BadCorrelation'],
    'a wrong matrix shape'
);

# Scenario: Perl limit warnings.
{
    my @warn;
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $r = omega_matter( $flat, { value => 0.0005, std_dev => 0.001 } );
    ok( defined $r->{value}, 'the full result is returned' );
    is( $r->{warnings}, [ { kind => 'near_limit', input => 'z' } ], 'warnings name the input' );
    like( $warn[0], qr/near_limit:\ z/x, 'carp emits near_limit' );
    @warn = ();
    omega_matter( $flat, { value => 1, std_dev => 0.001 } );
    is( \@warn, [], 'no warning inside the range' );
}

# Scenario: Perl seam outcomes (a corner at ok0 = 0 gives the full result).
my $curved = { kind => 1, h0 => 70, om0 => 0.3, ode0 => { value => 0.7, std_dev => 0.001 } };
my $corner = luminosity_distance( $curved, { value => 1, std_dev => 0.01 } );
ok( $corner->{std_dev} > 0 && $corner->{std_dev} == $corner->{std_dev}, 'corner: full result' );

# Scenario: linked inputs use the full covariance.
my $m    = { h0    => { value => 70, std_dev => 2 }, om0 => { value => 0.3, std_dev => 0.01 } };
my $z    = { value => 1, std_dev => 0.01 };
my @s    = ( 2, 0.01, 0, 0, 0, 0, 0, 0.01 );
my @corr = map {
    my $i = $_;
    [ map { $i == $_ ? 1 : 0 } 0 .. 7 ]
} 0 .. 7;
$corr[0][1] = $corr[1][0] = -0.8;
my $free   = luminosity_distance( $m, $z );
my $linked = luminosity_distance( $m, $z, { correlation => \@corr } );
my $var    = 0;
for my $i ( 0 .. 7 ) {
    for my $j ( 0 .. 7 ) {
        $var += $linked->{gradient}[$i] * $s[$i] * $corr[$i][$j] * $linked->{gradient}[$j] * $s[$j];
    }
}
ok( close_to( sqrt $var, $linked->{std_dev} ), 'correlated std_dev matches the gradient formula' );
ok( $linked->{std_dev} < $free->{std_dev},     'negative correlation lowers the deviation' );

# Scenario: Perl usage page.
open my $page, '<', File::Spec->catfile( $root, 'docs', 'perl.md' ) or croak "perl.md: $!";
local $/ = undef;
my $doc = <$page>;
close $page or croak "perl.md: $!";
my ( $intro, $later ) = split /^\#\#\ Measured\ inputs\ and\ uncertainty/mx, $doc, 2;
ok( defined $later, 'the page has a measured inputs section' );
unlike( $intro =~ s/\A(.*?)\#\#\ Install.*/$1/sxr,
    qr/uncertain/ix, 'the plain introduction omits uncertainty' );
like( $later, qr/plain\ call.*does\ not\ change/sx, 'plain calls do not change' );
like( $later, qr/independent/x,                     'independence is stated' );
like( $later, qr/correlation\ =>/x,                 'correlated example' );

# Scenario: Perl delivery checks.
ok( time - $started < 60, 'the test runs in under one minute' );

done_testing;

1;
