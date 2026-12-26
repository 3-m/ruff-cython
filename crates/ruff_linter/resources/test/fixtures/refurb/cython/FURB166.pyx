# FURB166: int-on-sliced-str
# Use str.removeprefix instead of int(str[n:])

# Python baseline - should fire
num_str = "0xABC"
num = int(num_str[2:], 16)  # FURB166

# cdef function
cdef void cdef_convert():
    s = "0xFF"
    result = int(s[2:], 16)  # FURB166
    binary = "0b1010"
    val = int(binary[2:], 2)  # FURB166

# cpdef function
cpdef int cpdef_convert(str s):
    return int(s[2:], 16)  # FURB166

# cdef class with methods
cdef class Converter:
    def def_method(self):
        return int("0xDEAD"[2:], 16)  # FURB166
    
    cdef int cdef_method(self, str s):
        return int(s[2:], 8)  # FURB166
    
    cpdef int cpdef_method(self, str s):
        return int(s[2:], 2)  # FURB166

# Negative case - should not fire
correct = int("0xFF", 16)
ok = int("0xFF"[3:], 16)
