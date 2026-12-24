use strict; use warnings;
use Math::RiceMath::Cosmo qw(luminosity_distance transfer_eh98 hubble_time);
my $r = luminosity_distance({h0=>{value=>70,std_dev=>2}, om0=>{value=>0.3,std_dev=>0.01}}, {value=>1,std_dev=>0.01});
print join(' ', $r->{value}, $r->{std_dev}, @{$r->{gradient}}), "\n";
print luminosity_distance({h0=>70,om0=>0.3},1), "\n";
my $t = transfer_eh98({value=>0.1,std_dev=>0.001}, 0.3, 0.05, 0.7, 2.725);
print join(' ', $t->{value}, $t->{std_dev}, @{$t->{gradient}}), "\n";
