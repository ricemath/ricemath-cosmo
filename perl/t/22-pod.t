use strict;
use warnings;
use Test2::V0;
use File::Find ();
use File::Spec ();
use File::Temp ();
use FindBin    ();
use IPC::Open3 ();
use Pod::Checker;
use Symbol ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $lib  = File::Spec->catdir( $root,         'lib' );
my $main = File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Cosmo.pm' );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or die "cannot open $path: $!";
    local $/ = undef;
    return scalar <$fh>;
}

my @pms;
File::Find::find( { wanted => sub { push @pms, $File::Find::name if /\.pm\z/sx }, no_chdir => 1 }, $lib );
@pms = sort @pms;
ok( scalar @pms >= 3, 'the lib folder has the module files' );

for my $pm (@pms) {
    my $text = q{};
    open my $out, '>', \$text or die "cannot open string: $!";
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $pm, $out );
    close $out;
    is( $checker->num_errors,   0, "$pm has no POD errors" )   or diag $text;
    is( $checker->num_warnings, 0, "$pm has no POD warnings" ) or diag $text;
}

my $source = slurp($main);
my @head1  = $source =~ /^=head1[ ]+(.+?)\s*$/gmx;
is(
    \@head1,
    [   'NAME',                      'VERSION',  'SYNOPSIS', 'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE',
    ],
    'all 13 required head1 sections exist in order'
);
like( $source, qr{https://justanyone\.com}x, 'the license section links to the author site' );

# POD coverage of every exported function.
ok( eval { require Math::RiceMath::Cosmo; 1 }, 'the module loads' ) or BAIL_OUT('cannot load the module');
my %doc;
for my $block ( split /^(?==head[12][ ])/mx, $source ) {
    next if $block !~ /\A=head2[ ]+(\S+)[^\n]*\n(.*)\z/sx;
    my ( $name, $body ) = ( $1, $2 );
    $body =~ s/^=cut.*\z//msx;
    $doc{$name} = $body;
}
my @exports = @Math::RiceMath::Cosmo::EXPORT_OK;
ok( scalar @exports > 0, 'the module has exports' );
for my $name (@exports) {
    ok( defined $doc{$name} && $doc{$name} =~ /\S/x, "$name has a head2 section with text" );
}

# The SYNOPSIS must run.
my ($synopsis) = $source =~ /^=head1[ ]+SYNOPSIS\s*\n(.*?)^=head1[ ]/msx;
my @code;
for my $line ( split /\n/x, $synopsis // q{} ) {
    if ( $line =~ /^[ ]{4}(.*)/x ) { push @code, $1; next; }
    if ( $line =~ /^\s*$/x )       { push @code, q{} if @code; next; }
    last if @code;
}
my $code = join "\n", @code;
$code =~ s/\s+\z//x;
$code .= "\n";
like( $code, qr/use\s+Math::RiceMath::Cosmo/x, 'the SYNOPSIS loads the module' );
unlike( $code, qr/^\s*print\s+"version\s+\$Math::RiceMath::Cosmo::VERSION/mx, 'the SYNOPSIS does not only print the version' );
like( $code, qr/\b(?:printf|print|say)\b/x, 'the SYNOPSIS prints a result' );

my $tmp = File::Temp->new( SUFFIX => '.pl' );
print {$tmp} $code;
close $tmp or die "cannot close temp file: $!";
my $err = Symbol::gensym();
my $pid = IPC::Open3::open3( my $in, my $child_out, $err, $^X, "-I$lib", $tmp->filename );
close $in;
my ( $stdout, $stderr ) = do {
    local $/ = undef;
    ( scalar <$child_out>, scalar <$err> );
};
waitpid $pid, 0;
my $status = $? >> 8;
$stdout //= q{};
$stderr //= q{};
SKIP: {
    skip 'no native ricemath-cosmo library on this machine', 2
        if $status != 0 && !$ENV{RICEMATH_COSMO_LIB} && $stderr =~ /LibraryNotFound|library/ix;
    is( $status, 0, 'the SYNOPSIS exits 0' ) or diag $stderr;
    like( $stdout, qr/\S/x, 'the SYNOPSIS prints non-empty output' );
}

# Changes mentions the current version.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::Cosmo::VERSION;
$version =~ s/\Av//x;
like( slurp($changes), qr/\Q$version\E/x, 'Changes mentions the current version' );

done_testing;
