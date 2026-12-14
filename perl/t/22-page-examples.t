package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use File::Temp qw(tempdir);
use FindBin    ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $lib  = File::Spec->catdir( $root, 'perl', 'lib' );
my $path = File::Spec->catfile( $root, 'docs', 'perl.md' );

open my $fh, '<', $path or croak "$path: $!";
local $/ = undef;
my $doc = <$fh>;
close $fh or croak "$path: $!";

my @pairs;
while ( $doc =~ m{- \*\*Example:\*\*\n\n```perl\n(.*?)\n```\n\n```text\n(.*?)\n```}gs ) {
    push @pairs, [ $1, $2 ];
}
my $headings = () = $doc =~ /- \*\*Example:\*\*/g;
is( scalar @pairs, $headings, 'each example heading has a perl block and a text block' );

my $script = "use strict;\nuse warnings;\nuse Math::RiceMath::Cosmo;\n"
    . "BEGIN { Math::RiceMath::Cosmo->import(\@Math::RiceMath::Cosmo::EXPORT_OK); }\n";
for my $i ( 0 .. $#pairs ) {
    $script .= "{\n    print \"=== $i\\n\";\n    my \$c = { h0 => 70, om0 => 0.3 };\n$pairs[$i][0]\n}\n";
}

my $dir  = tempdir( CLEANUP => 1 );
my $file = File::Spec->catfile( $dir, 'examples.pl' );
open my $out, '>', $file or croak "$file: $!";
print {$out} $script or croak "$file: $!";
close $out or croak "$file: $!";

my $text = qx{"$^X" "-I$lib" "$file" 2>&1};
is( $? >> 8, 0, 'the examples run' ) or diag $text;
my @parts = split /^=== \d+\n/m, $text;
shift @parts;
is( scalar @parts, scalar @pairs, 'every example printed' );
for my $i ( 0 .. $#pairs ) {
    my $got = defined $parts[$i] ? $parts[$i] : q{};
    $got =~ s/\n+\z//;
    is( $got, $pairs[$i][1], "example $i prints the text of the page" );
}

done_testing;
