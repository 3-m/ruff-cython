# FURB116: f-string-number-format

# Python case
def number_format():
    num = 1337
    print(bin(num)[2:])  # FURB116
    print(hex(num)[2:])  # FURB116
    print(oct(num)[2:])  # FURB116

# Cython cdef case
cdef format_numbers_cdef():
    cdef int n = 42
    cdef str result = bin(n)[2:]  # FURB116
    return result

# Cython cpdef case
cpdef format_numbers():
    n = 42
    result = bin(n)[2:]  # FURB116
    return result

# Cython cdef class case
cdef class NumberFormatter:
    def format_hex(self):
        n = 255
        result = hex(n)[2:]  # FURB116
        return result
