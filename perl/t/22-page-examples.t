package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use File::Temp qw(tempdir);
use FindBin    ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
plan( skip_all => 'repository checkout required' ) if !-e File::Spec->catfile( $root, '.git' );
my $lib  = File::Spec->catdir( $root, 'perl', 'lib' );
my $path = File::Spec->catfile( $root, 'docs', 'perl.md' );

open my $fh, '<', $path or croak "$path: $!";
local $/ = undef;
my $doc = <$fh>;
close $fh or croak "$path: $!";

my @pairs;
my $head_re = qr{ - [ ] \*\*Example:\*\* \n\n }x;
my $perl_re = qr{ ```perl \n (.*?) \n``` \n\n }xs;
my $text_re = qr{ ```text \n (.*?) \n``` }xs;
my $pair_re = qr{ $head_re $perl_re $text_re }x;
while ( $doc =~ m{$pair_re}gx ) {
    push @pairs, [ $1, $2 ];
}
my $headings = () = $doc =~ m{ - [ ] \*\*Example:\*\* }gx;
is( scalar @pairs, $headings, 'each example heading has a perl block and a text block' );

my $dir = tempdir( CLEANUP => 1 );
for my $i ( 0 .. $#pairs ) {
    # Each example is written as it is on the page, with no line added, and run alone.
    my $file = File::Spec->catfile( $dir, "example_$i.pl" );
    open my $out, '>', $file or croak "$file: $!";
    print {$out} $pairs[$i][0], "\n" or croak "$file: $!";
    close $out                       or croak "$file: $!";

    open my $run, '-|', $^X, "-I$lib", $file or croak "run: $!";
    my $text = do { local $/ = undef; <$run> };
    $text = q{} if !defined $text;
    close $run;
    is( $? >> 8, 0, "example $i runs" ) or diag $text;
    $text =~ s{ \n+ \z }{}x;
    is( $text, $pairs[$i][1], "example $i prints the text of the page" );
}

done_testing;

1;
