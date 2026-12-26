# E225: missing-whitespace-around-operator

# Python baseline
x=1  # E225
y = 1

# cdef function
cdef int f(int a):
    z=2  # E225
    return a

# cpdef function
cpdef int g(int a):
    z=3  # E225
    return a

# cdef class
cdef class C:
    cdef int x
    
    def method(self):
        z=4  # E225
        return z

# Address-of is a unary operator, and so needs no space on either side.
cdef int value = 1
cdef int *pointer = &value
address = &value
call(&value)
element = &array[0]
cast_address = <int*>&value
cdef int *spaced_pointer = & value

# Debug f-string expressions are displayed verbatim and must not be rewritten.
debug = f"{3*x+15=}"
debug_format = f"{x=:>10}"
debug_conversion = f"{x=!r}"
debug_nested_format = f"{x=:{width}10}"
debug_nested_fstring = f"{f'{x=}'=}"
debug_multiline = f"""{x=
}"""
debug_spaces = f"{x = }"

# Only the non-debug field is checked.
debug_mixed = f"{3*x+15=} {4*y+2}"  # E226 E226

# This is a comparison, not a debug expression.
debug_comparison = f"{a==b}"  # E225

# T-string equivalents preserve debug expressions too.
t_debug_format = t"{x=:>10}"
t_debug_conversion = t"{x=!r}"
t_debug_nested_format = t"{x=:{width}10}"
t_debug_spaces = t"{x = }"
