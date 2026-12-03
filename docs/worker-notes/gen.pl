use strict;
use warnings;
use Math::RiceMath::Cosmo ();
my $t = do { local $/ = undef; open my $f, '<', 'perl/t/03-part3.t' or die; <$f> };
my ( @models, %inputs );
$t =~ /(\@models = .*?\n\);\n)/sx or die 'models';
my $m = $1;
$t =~ /(%inputs = .*?\n\);\n)/sx or die 'inputs';
my $i = $1;
eval "$m $i; 1" or die $@;
for my $name ( sort keys %inputs ) {
    my @bits;
    for my $single ( 0, 1 ) {
        for my $k ( 0, 1 ) {
            my $f = Math::RiceMath::Cosmo->can( $name . ( $single ? '_f32' : q{} ) );
            my $v = $f->( $models[$k], @{ $inputs{$name}[$k] } );
            push @bits, unpack 'H*', pack( $single ? 'f>' : 'd>', $v );
        }
    }
    print join( q{ }, $name, @bits ), "\n";
}
