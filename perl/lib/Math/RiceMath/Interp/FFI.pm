package Math::RiceMath::Interp::FFI;
use strict;
use warnings;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Interp::Error;
{
    package Math::RiceMath::Interp::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
        double expected_value double found_value string(32) field string(128) reason));
}
{
    package Math::RiceMath::Interp::FFI::End;
    use FFI::Platypus::Record;
    record_layout_1(qw(sint32 kind double left double right));
}
{
    package Math::RiceMath::Interp::FFI::End32;
    use FFI::Platypus::Record;
    record_layout_1(qw(sint32 kind float left float right));
}
{
    package Math::RiceMath::Interp::FFI::Grid;
    use FFI::Platypus::Record;
    record_layout_1(qw(opaque x size_t nx opaque y size_t ny opaque z));
}
my ( $ffi, %functions );
sub library {
    return $ffi if $ffi;
    my $root = dirname(dirname(dirname(dirname(dirname(dirname(__FILE__))))));
    my $default = File::Spec->rel2abs(File::Spec->catfile($root, 'target', 'release',
        'libricemath_interp_capi.' . ($^O eq 'darwin' ? 'dylib' : 'so')));
    my $path = $ENV{RICEMATH_INTERP_LIB} // $default;
    Math::RiceMath::Interp::Error::LibraryNotFound->throw(
        message => "Library not found: RICEMATH_INTERP_LIB=$path; default=$default") if !-f $path;
    $ffi = FFI::Platypus->new(api => 2, lib => $path);
    $ffi->type('record(Math::RiceMath::Interp::FFI::Detail)*' => 'detail');
    $ffi->type('record(Math::RiceMath::Interp::FFI::Grid)*' => 'grid');
    $ffi->type('record(Math::RiceMath::Interp::FFI::End)' => 'end');
    $ffi->type('record(Math::RiceMath::Interp::FFI::End32)' => 'end32');
    return $ffi;
}
sub clean_text {
    my ($text) = @_;
    $text =~ s/\x00.*\z//msx;
    return $text;
}
sub failure {
    my ($detail) = @_;
    my $code = $detail->code;
    return if !$code;
    my $kind = $code & 255;
    my %fields = (status => $code, kind => $kind, position => ($code >> 8) - 1,
        field => clean_text($detail->field), reason => clean_text($detail->reason));
    $fields{kind_name} = library()->function('rm_interp_error_kind_name', ['sint32'], 'string')->call($code);
    my $bit = 1;
    for my $key (qw(expected found index expected_value found_value)) {
        $fields{$key} = $detail->$key if $detail->set & $bit;
        $bit *= 2;
    }
    my $class = $Math::RiceMath::Interp::Error::KINDS[$kind] // 'UnknownError';
    Math::RiceMath::Interp::Error->can('throw')->("Math::RiceMath::Interp::Error::$class", %fields);
    return;
}
sub length_check {
    my ($array, $needed, $field, $position, $minimum) = @_;
    my $found = ref $array eq 'ARRAY' ? scalar @{$array} : 0;
    return if ref $array eq 'ARRAY' && ($minimum ? $found >= $needed : $found == $needed);
    my $detail = Math::RiceMath::Interp::FFI::Detail->new(code => ($minimum ? 5 : 4) + 256 * ($position + 1),
        set => 3, expected => $needed, found => $found, field => $field, reason => q{});
    failure($detail);
    return;
}
sub invoke {
    my ($row, $single, @values) = @_;
    my ($name, $cname, $args) = @{$row};
    my %v; @v{split /\s+/msx, $args} = @values;
    my $f = library();
    my $pack = $single ? 'f*' : 'd*';
    my $real = $single ? 'float' : 'double';
    my (@types, @call, @buffers, @copy);
    my $n = scalar @{ $v{x} // $v{v} // [] };
    my $ny = scalar @{ $v{y} // [] };
    my $grid = exists $v{z};
    my @cnames = split /\s+/msx, $args;
    @cnames = grep { $_ ne 'name' && $_ ne 'len' } @cnames;
    for my $arg (@cnames) {
        if ($arg eq 'p') {
            push @types, $real, $real; push @call, @{$v{p}}; next;
        }
        if ($arg eq 'end') {
            my $class = __PACKAGE__ . ($single ? '::End32' : '::End');
            push @types, $single ? 'end32' : 'end';
            push @call, $class->new(%{$v{end}}); next;
        }
        if (ref $v{$arg} eq 'ARRAY') {
            my $needed = $arg eq 'z' ? $n * $ny : $arg eq 'slopes' ? 3 * $n * $ny : $n;
            $needed = $grid ? 3 * ($n > $ny ? $n : $ny) : $name eq 'periodic_spline_slopes' ? 2 * $n : $n if $arg eq 'work';
            $needed = $ny if $grid && $arg eq 'y';
            length_check($v{$arg}, $needed, $arg, scalar @call, $arg eq 'work');
            push @buffers, pack $pack, @{$v{$arg}};
            my ($ptr) = scalar_to_buffer($buffers[-1]);
            push @types, 'opaque'; push @call, $ptr;
            push @copy, [$arg, $#buffers] if $arg =~ /\A(?:d|work|slopes)\z/msx;
            if (!$grid && ($arg eq 'y' || ($arg eq 'x' && $name !~ /slopes/msx) || $arg eq 'v')) {
                push @types, 'size_t'; push @call, $n;
            }
            next;
        }
        push @types, $arg eq 't' ? $real : $arg eq 'min_points' ? 'size_t' : 'sint32';
        push @call, $v{$arg};
    }
    if ($grid) {
        my @pointers = splice @call, 0, 3; splice @types, 0, 3;
        unshift @call, Math::RiceMath::Interp::FFI::Grid->new(x => $pointers[0], nx => $n,
            y => $pointers[1], ny => $ny, z => $pointers[2]); unshift @types, 'grid';
    }
    length_check($v{v}, $v{len}, 'y', 0, 0) if $name eq 'check_values';
    my $output = $name eq 'find_interval' ? pack('J', 0) : pack($pack, 0, 0, 0);
    if ($name eq 'find_interval' || $name eq 'bilinear' || $name eq 'bicubic') {
        my ($ptr) = scalar_to_buffer($output); push @call, $ptr; push @types, 'opaque';
    }
    my $detail = Math::RiceMath::Interp::FFI::Detail->new;
    my $symbol = $cname . ($single ? '_f32' : q{});
    my $fn = $functions{$symbol} //= $f->function($symbol, [@types, 'detail'], 'sint32');
    $fn->call(@call, $detail);
    $detail->field($v{name}) if $detail->code && exists $v{name};
    failure($detail);
    for my $copy (@copy) { @{$v{$copy->[0]}} = unpack $pack, $buffers[$copy->[1]]; }
    return unpack 'J', $output if $name eq 'find_interval';
    if ($name eq 'bilinear' || $name eq 'bicubic') {
        my @out = unpack $pack, $output; my %result; @result{qw(value dx dy)} = @out; return \%result;
    }
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::Interp::FFI - Internal C ABI loader and records

=head1 DESCRIPTION

Uses RICEMATH_INTERP_LIB when set, otherwise the repository release library.
Owns each call's buffers, descriptors and error detail. This module is internal.

=head1 LICENSE

MIT OR Apache-2.0

=cut
