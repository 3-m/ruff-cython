cdef extern from *:
    cdef cppclass Point:
        Point(int, int)

cdef int left, right, value
cdef int *pointer

value.ps = value.as = 0

cast = < int > left
checked = < Point ? > value
pointer_cast = < char * > & pointer[0]
cast_sum = (< int > left) + right
cast_product = < int > (left + right)
cast_call = consume(< int > left)
cast_comment = (< int >  # cast before use
    left)
cast_own_line_comment = (
    <int>
    # Comment between the cast and its operand.
    left
)
cast_call_comment = consume(
    <int>
    # Preserve comments inside a cast passed as an argument.
    left
)

type_size = sizeof( int * )
value_size = sizeof( left + right )
size_sum = sizeof(left) + right
size_call = consume(sizeof(left))

address = & value
address_index = (& pointer)[0]
address_call = consume(& value)
address_comment = (&  # take the address
    value)
address_own_line_comment = (
    &
    # Comment between the address operator and its operand.
    value
)
address_nested = & &value
address_nested_comment = (
    & &
    # Preserve comments and separation between nested address operators.
    value
)

allocated = new  Point( 1,2 )
allocated_call = consume(new Point(1, 2))

null_compare = NULL == pointer
null_call = consume(NULL)

with nogil:
    value += 1

with gil( value > 0 ):
    value += 1

cdef char lower = c'X'
cdef char upper = C'X'
cdef char newline = c'\n'
cdef char nul = c'\0'
cdef char hex_escape = c'\x41'
cdef char double_quote = c"A"
cdef char triple_quote = c'''X'''
char_compare = c'X' == value
char_call = consume(c'X')
legacy_unicode = ur"unchanged"
legacy_unicode_reverse = ru'unchanged'

cdef unsigned suffix_u = 10u
cdef long suffix_l = 10l
cdef long long suffix_ll = 10Ll
cdef unsigned long suffix_ul = 10Lu
cdef unsigned long long suffix_ull = 10llu
cdef unsigned long long suffix_hex = 0xffff_ffffllu
cdef unsigned long suffix_octal = 0o7lu
cdef unsigned long suffix_binary = 0b1010ul
cdef unsigned long suffix_underscores = 1_0uL

commented_sizeof = sizeof(  # measured in bytes
    left
)
commented_new = new Point(  # Cartesian coordinates
    1,
    2,
)
with nogil(  # only release conditionally
    value > 0
):
    value += 1
