package main;

use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec     ();
use lib File::Spec->catdir( dirname(__FILE__), 'lib' );
use Test2::V0;
use Replay ();

# Given RICEMATH_COSMO_RESULTS unset, when the path is read, then it dies naming the variable.
{
    local $ENV{RICEMATH_COSMO_RESULTS};
    delete $ENV{RICEMATH_COSMO_RESULTS};
    like( dies { Replay::results_path() }, qr/RICEMATH_COSMO_RESULTS/x, 'unset variable is named' );
}

# Without the variable the whole file stops here with the same message.
my $path = Replay::results_path();
my $data = Replay::read_results($path);
my @rows = @{ $data->{rows} };

# Given the file, when counted, then the R count equals END and every function has a line.
is( scalar @rows, $data->{end}, 'R count equals END' );
for my $precision (qw(f64 f32)) {
    my %seen = map { $_->{name} => 1 } grep { $_->{precision} eq $precision } @rows;
    for my $name ( Replay::functions() ) {
        ok( $seen{$name}, "$precision $name has a line" );
    }
}

# Given each R line, when replayed, then status, result bits and detail field are the same.
my @diffs;
for my $row (@rows) {
    my $got = Replay::replay_row($row);
    my @bad = grep { $got->{$_} ne $row->{$_} } qw(status results input);
    next if !@bad;
    push @diffs,
        join q{ }, "$row->{precision} $row->{name} $row->{source}:",
        map {"$_ want $row->{$_} got $got->{$_}"} @bad;
}
note( 'replayed lines: ' . scalar @rows . ', differences: ' . scalar @diffs );
note($_) for @diffs[ 0 .. ( $#diffs < 9 ? $#diffs : 9 ) ];
is( \@diffs, [], 'every R line has the same status, bits and detail field' );

done_testing;
