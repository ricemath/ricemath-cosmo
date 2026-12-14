package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin    ();

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $root     = File::Spec->catdir( $perl_dir,     File::Spec->updir );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $perl_dir );
            $rel =~ s{\\}{/}gx;
            return
                   if $rel =~ m{^(?:blib|_build)/}x
                || $rel    =~ m{^(?:Makefile|Makefile\.old|pm_to_blib)$}x
                || $rel    =~ m{^(?:META\.(?:yml|json)|MYMETA\.\w+)$}x;
            $on_disk{$rel} = 1;
        },
    },
    $perl_dir
);

open my $fh, '<', File::Spec->catfile( $perl_dir, 'MANIFEST' ) or croak "MANIFEST: $!";
my %listed = map { s/\s+.*//srx => 1 } grep {/\S/x} <$fh>;
close $fh;

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-e File::Spec->catfile( $perl_dir, $_ ) } sort keys %listed ],
    [], 'every MANIFEST line exists' );

require Math::RiceMath::Cosmo;
require version;
ok( version::is_strict($Math::RiceMath::Cosmo::VERSION), '$VERSION is a strict CPAN version' );

# The version of Cargo.toml is checked only inside the repository.
my $cargo_file = File::Spec->catfile( $root, 'Cargo.toml' );
if ( -f $cargo_file ) {
    open my $cargo, '<', $cargo_file or croak "Cargo.toml: $!";
    my $cargo_version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /^version\s*=\s*"([^"]+)"/x ) { $cargo_version = $1; last }
    }
    close $cargo;
    ( my $perl_version = $Math::RiceMath::Cosmo::VERSION ) =~ s/^v//x;
    is( $perl_version, $cargo_version, '$VERSION equals Cargo.toml' );
}
ok( Math::RiceMath::Cosmo->can('import'), 'the module loads' );

done_testing;

1;
