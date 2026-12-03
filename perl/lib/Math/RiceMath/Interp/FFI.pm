package Math::RiceMath::Interp::FFI;
use strict;
use warnings;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename        qw(dirname);
use File::Spec;
use Math::RiceMath::Interp::Error;
{

    package Math::RiceMath::Interp::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records require separate layout classes.
    use FFI::Platypus::Record;
    record_layout_1(
        qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
            double expected_value double found_value string(32) field string(128) reason)
    );
}
{

    package Math::RiceMath::Interp::FFI::End;       ## no critic (Modules::ProhibitMultiplePackages) -- ABI records require separate layout classes.
    use FFI::Platypus::Record;
    record_layout_1(qw(sint32 kind double left double right));
}
{

    package Math::RiceMath::Interp::FFI::End32;     ## no critic (Modules::ProhibitMultiplePackages) -- ABI records require separate layout classes.
    use FFI::Platypus::Record;
    record_layout_1(qw(sint32 kind float left float right));
}
{

    package Math::RiceMath::Interp::FFI::Grid;      ## no critic (Modules::ProhibitMultiplePackages) -- ABI records require separate layout classes.
    use FFI::Platypus::Record;
    record_layout_1(qw(opaque x size_t nx opaque y size_t ny opaque z));
}
my ( $ffi, %functions );

sub library {
    return $ffi if $ffi;
    my $root    = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my $default = File::Spec->rel2abs(
        File::Spec->catfile(
            $root,     'target',
            'release', 'libricemath_interp_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' )
        )
    );
    my $path = $ENV{RICEMATH_INTERP_LIB} // $default;
    Math::RiceMath::Interp::Error::LibraryNotFound->throw(
        message => "Library not found: RICEMATH_INTERP_LIB=$path; default=$default" )
        if !-f $path;
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    $ffi->type( 'record(Math::RiceMath::Interp::FFI::Detail)*' => 'detail' );
    $ffi->type( 'record(Math::RiceMath::Interp::FFI::Grid)*'   => 'grid' );
    $ffi->type( 'record(Math::RiceMath::Interp::FFI::End)'     => 'end' );
    $ffi->type( 'record(Math::RiceMath::Interp::FFI::End32)'   => 'end32' );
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
    my $kind   = $code & 255;
    my %fields = (
        status   => $code,
        kind     => $kind,
        position => ( $code >> 8 ) - 1,
        field    => clean_text( $detail->field ),
        reason   => clean_text( $detail->reason )
    );
    $fields{kind_name}
        = library()->function( 'rm_interp_error_kind_name', ['sint32'], 'string' )->call($code);
    my $bit = 1;
    for my $key (qw(expected found index expected_value found_value)) {
        $fields{$key} = $detail->$key if $detail->set & $bit;
        $bit *= 2;
    }
    my $class = $Math::RiceMath::Interp::Error::KINDS[$kind] // 'UnknownError';
    Math::RiceMath::Interp::Error->can('throw')
        ->( "Math::RiceMath::Interp::Error::$class", %fields );
    return;
}

sub length_check {
    my ( $array, $needed, $field, $position, $minimum ) = @_;
    my $found = ref $array eq 'ARRAY' ? scalar @{$array} : 0;
    return if ref $array eq 'ARRAY' && ( $minimum ? $found >= $needed : $found == $needed );
    my $detail = Math::RiceMath::Interp::FFI::Detail->new(
        code     => ( $minimum ? 5 : 4 ) + 256 * ( $position + 1 ),
        set      => 3,
        expected => $needed,
        found    => $found,
        field    => $field,
        reason   => q{}
    );
    failure($detail);
    return;
}

sub array_argument {
    my ( $state, $arg ) = @_;
    my ( $v, $name, $n, $ny, $grid ) = @{$state}{qw(v name n ny grid)};
    my $needed = $n;
    $needed = $n * $ny     if $arg eq 'z';
    $needed = 3 * $n * $ny if $arg eq 'slopes';
    $needed = $ny          if $grid && $arg eq 'y';
    if ( $arg eq 'work' ) {
        $needed
            = $grid                             ? 3 * ( $n > $ny ? $n : $ny )
            : $name eq 'periodic_spline_slopes' ? 2 * $n
            :                                     $n;
    }
    length_check( $v->{$arg}, $needed, $arg, scalar @{ $state->{call} }, $arg eq 'work' );
    push @{ $state->{buffers} }, pack $state->{pack}, @{ $v->{$arg} };
    my ($ptr) = scalar_to_buffer( $state->{buffers}[-1] );
    push @{ $state->{types} }, 'opaque';
    push @{ $state->{call} },  $ptr;
    push @{ $state->{copy} }, [ $arg, $#{ $state->{buffers} } ]
        if $arg =~ /\A(?:d|work|slopes)\z/msx;
    if ( !$grid && ( $arg eq 'y' || ( $arg eq 'x' && $name !~ /slopes/msx ) || $arg eq 'v' ) ) {
        push @{ $state->{types} }, 'size_t';
        push @{ $state->{call} },  $n;
    }
    return;
}

sub argument {
    my ( $state, $arg ) = @_;
    my $v = $state->{v};
    if ( $arg eq 'p' ) {
        length_check( $v->{p}, 2, 'p', 1, 0 );
        push @{ $state->{types} }, ( $state->{real} ) x 2;
        push @{ $state->{call} }, @{ $v->{p} };
    }
    elsif ( $arg eq 'end' ) {
        my $class = __PACKAGE__ . ( $state->{single} ? '::End32' : '::End' );
        push @{ $state->{types} }, $state->{single} ? 'end32' : 'end';
        push @{ $state->{call} },  $class->new( %{ $v->{end} } );
    }
    elsif ( $arg =~ /\A(?:x|y|v|z|work|d|slopes)\z/msx ) {
        array_argument( $state, $arg );
    }
    else {
        push @{ $state->{types} },
            $arg eq 't' ? $state->{real} : $arg eq 'min_points' ? 'size_t' : 'sint32';
        push @{ $state->{call} }, $v->{$arg};
    }
    return;
}

sub prepare {
    my ( $row,  $single, $values ) = @_;
    my ( $name, $cname,  $args )   = @{$row};
    my @names = split /\s+/msx, $args;
    Math::RiceMath::Interp::Error::InvalidInput->throw(
        kind      => 6,
        status    => 6,
        kind_name => 'invalid_input',
        field     => 'arguments',
        position  => -1,
        reason    => 'wrong argument count'
    ) if @names != @{$values};
    my %v;
    @v{@names} = @{$values};
    my $s = {
        v       => \%v,
        name    => $name,
        single  => $single,
        pack    => $single ? 'f*'    : 'd*',
        real    => $single ? 'float' : 'double',
        grid    => exists $v{z},
        types   => [],
        call    => [],
        buffers => [],
        copy    => []
    };
    for my $arg ( grep {/\A(?:x|y|v|z|work|d|slopes)\z/msx} @names ) {
        Math::RiceMath::Interp::Error::InvalidInput->throw(
            kind      => 6,
            status    => 6,
            kind_name => 'invalid_input',
            field     => $arg,
            position  => -1,
            reason    => 'expected an array reference'
        ) if ref $v{$arg} ne 'ARRAY';
    }
    $s->{n}  = scalar @{ $v{x} // $v{v} };
    $s->{ny} = scalar @{ $v{y} // [] };
    argument( $s, $_ ) for grep { $_ ne 'name' && $_ ne 'len' } @names;
    if ( $s->{grid} ) {
        my @pointers = splice @{ $s->{call} }, 0, 3;
        splice @{ $s->{types} }, 0, 3;
        unshift @{ $s->{call} },
            Math::RiceMath::Interp::FFI::Grid->new(
            x  => $pointers[0],
            nx => $s->{n},
            y  => $pointers[1],
            ny => $s->{ny},
            z  => $pointers[2]
            );
        unshift @{ $s->{types} }, 'grid';
    }
    length_check( $v{v}, $v{len}, 'y', 0, 0 ) if $name eq 'check_values';
    return $s;
}

sub invoke {
    my ( $row, $single, @values ) = @_;
    my $f      = library();
    my $s      = prepare( $row, $single, \@values );
    my $name   = $s->{name};
    my $output = $name eq 'find_interval' ? pack( 'J', 0 ) : pack( $s->{pack}, 0, 0, 0 );
    if ( $name eq 'find_interval' || $name eq 'bilinear' || $name eq 'bicubic' ) {
        my ($ptr) = scalar_to_buffer($output);
        push @{ $s->{call} },  $ptr;
        push @{ $s->{types} }, 'opaque';
    }
    my $detail = Math::RiceMath::Interp::FFI::Detail->new;
    my $symbol = $row->[1] . ( $single ? '_f32' : q{} );
    my $fn     = $functions{$symbol}
        //= $f->function( $symbol, [ @{ $s->{types} }, 'detail' ], 'sint32' );
    $fn->call( @{ $s->{call} }, $detail );
    $detail->field( $s->{v}{name} ) if $detail->code && exists $s->{v}{name};
    failure($detail);
    for my $copy ( @{ $s->{copy} } ) {
        @{ $s->{v}{ $copy->[0] } } = unpack $s->{pack}, $s->{buffers}[ $copy->[1] ];
    }
    return unpack 'J', $output if $name eq 'find_interval';
    if ( $name eq 'bilinear' || $name eq 'bicubic' ) {
        my @out = unpack $s->{pack}, $output;
        my %result;
        @result{qw(value dx dy)} = @out;
        return \%result;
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
