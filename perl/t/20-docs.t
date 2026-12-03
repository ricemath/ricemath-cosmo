package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();
use Math::RiceMath::Cosmo ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $doc_path = File::Spec->catfile( $root, 'docs', 'perl.md' );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

ok( -f $doc_path, 'the Perl document exists' );
ok( -f $script,   'the checked example exists' );
if ( !-f $doc_path || !-f $script ) { done_testing; exit 1 }

my $doc = read_text($doc_path);
my ($code) = $doc =~ / ^```perl\n (.*?) ^``` /msx;
is( $code, read_text($script), 'the Perl block equals the complete example script' );
my ($expected) = $doc =~ / <!--\ expected\ output\ of\ perl\/examples\/example.pl\ -->
    \s* ```text\n (.*?) ^``` /msx;
ok( defined $expected, 'the marked output block exists' );

open my $run, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "run example: $!";
my @actual = <$run>;
my $success = close $run;
ok( $success, 'the example exits successfully' );
my @expected = defined $expected ? split( /(?<=\n)/x, $expected ) : ();
is( scalar @actual, scalar @expected, 'the output line count matches' );
for my $index ( 0 .. $#expected ) {
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}
for my $name (@Math::RiceMath::Cosmo::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/x, "API documents $name" );
}

done_testing;

1;
