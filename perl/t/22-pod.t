package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find ();
use File::Spec ();
use File::Temp ();
use FindBin    ();
use Pod::Checker;
use Math::RiceMath::Cosmo ();

my $root = File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, File::Spec->updir ) );
my $lib  = File::Spec->catdir( $root, 'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Cosmo.pm) );

# Bound this standalone test, including execution of the documented program.
local $SIG{ALRM} = sub { croak 'POD checks exceeded 45 seconds' };
alarm 45;

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "cannot close $path: $!";
    return $text;
}

# Given all module files, when Pod::Checker runs, then no errors or warnings occur.
sub check_modules {
    my @pms;
    File::Find::find(
        {   wanted   => sub { push @pms, $File::Find::name if /\.pm\z/sx && -f },
            no_chdir => 1,
        },
        $lib
    );
    ok( scalar @pms >= 3, 'the lib folder has the module files' );
    for my $pm ( sort @pms ) {
        my $text = q{};
        open my $out, '>', \$text or croak "cannot open string: $!";
        my $checker = Pod::Checker->new( -warnings => 2 );
        $checker->parse_from_file( $pm, $out );
        close $out or croak "cannot close POD diagnostics: $!";
        is( $checker->num_errors,   0, "$pm has no POD errors" )   or diag $text;
        is( $checker->num_warnings, 0, "$pm has no POD warnings" ) or diag $text;
    }
    return;
}

# Given the main POD, when headings and exports are checked, then each is documented.
sub check_coverage {
    my ($source) = @_;
    my @head1 = $source =~ /^=head1[ ]+(.+?)\s*$/gmx;
    is( \@head1,
        [   'NAME',                      'VERSION',
            'SYNOPSIS',                  'DESCRIPTION',
            'INSTALLATION',              'EXPORTS',
            'FUNCTIONS',                 'ERRORS',
            'NUMBER TYPES AND ACCURACY', 'SEE ALSO',
            'SUPPORT',                   'AUTHOR',
            'COPYRIGHT AND LICENSE',
        ],
        'all 13 required head1 sections exist in order'
    );
    like( $source, qr{https://justanyone\.com}x, 'POD links to the author site' );
    my %doc;
    for my $block ( split /^(?==head[12][ ])/mx, $source ) {
        if ( $block =~ /\A=head2[ ]+(\S+)[^\n]*\n(.*)\z/sx ) {
            my ( $name, $body ) = ( $1, $2 );
            $body =~ s/^=cut.*\z//msx;
            $body =~ s/^=.*$//gmx;
            $doc{$name} = $body;
        }
    }
    my @exports = @Math::RiceMath::Cosmo::EXPORT_OK;
    ok( scalar @exports > 0, 'the module has exports' );
    for my $name (@exports) {
        ok( defined $doc{$name} && $doc{$name} =~ /\S/x, "$name has a head2 section with text" );
        like( $doc{$name} // q{}, qr/Example:\s+\S/sx, "$name has an example" );
    }
    return;
}

sub synopsis_code {
    my ($source)   = @_;
    my ($synopsis) = $source =~ /^=head1[ ]+SYNOPSIS\s*\n(.*?)^=head1[ ]/msx;
    my @code;
    for my $line ( split /\n/x, $synopsis // q{} ) {
        if ( $line =~ /^[ ]{4}(.*)/x ) { push @code, $1;           next; }
        if ( $line =~ /^\s*$/x )       { push @code, q{} if @code; next; }
        last if @code;
    }
    return join "\n", @code;
}

# Given the SYNOPSIS, when Perl executes it, then it prints computed results.
sub check_synopsis {
    my ($source) = @_;
    my $code = synopsis_code($source);
    like( $code, qr/use\s+strict\s*;/x,                   'the SYNOPSIS enables strict' );
    like( $code, qr/use\s+warnings\s*;/x,                 'the SYNOPSIS enables warnings' );
    like( $code, qr/use\s+Math::RiceMath::Cosmo\s+qw\(/x, 'the SYNOPSIS imports functions' );
    unlike( $code, qr/\$[\w:]*VERSION\b/x, 'the SYNOPSIS does not only print the version' );
    my @calls = grep { $code =~ /\b\Q$_\E\s*\(/x } @Math::RiceMath::Cosmo::EXPORT_OK;
    ok( scalar @calls >= 2, 'the SYNOPSIS calls representative functions' );
    like( $code, qr/\b(?:printf|print|say)\b/x, 'the SYNOPSIS prints a result' );

    my $path  = eval { Math::RiceMath::Cosmo::FFI::library_path() };
    my $error = $@;
SKIP: {
        # Skip only a typed lookup failure with no explicit library override.
        skip 'no native ricemath-cosmo library on this machine', 2
            if !defined $path
            && !$ENV{RICEMATH_COSMO_LIB}
            && ref $error
            && $error->isa('Math::RiceMath::Cosmo::Error::LibraryNotFound');
        my $tmp = File::Temp->new( SUFFIX => '.pl' );
        print {$tmp} "$code\n" or croak "cannot write SYNOPSIS: $!";
        close $tmp             or croak "cannot close SYNOPSIS: $!";
        open my $run, '-|', $^X, "-I$lib", $tmp->filename or croak "cannot run SYNOPSIS: $!";
        my $stdout  = do { local $/ = undef; <$run> };
        my $success = close $run;
        ok( $success, 'the SYNOPSIS exits 0' );
        like( $stdout // q{}, qr/\S/x, 'the SYNOPSIS prints non-empty output' );
    }
    return;
}

check_modules();
my $source = slurp($main);
$source =~ s/\A.*?^__END__\s*\n//msx;
check_coverage($source);
check_synopsis($source);

# Given Changes, when its version is checked, then it names the current release.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::Cosmo::VERSION;
$version =~ s/\Av//x;
like(
    slurp($changes),
    qr/(?<![\d.])v?\Q$version\E(?![\d.])/x,
    'Changes mentions the current version'
);
alarm 0;
done_testing;

1;
