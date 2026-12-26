# FURB156: hardcoded-string-charset

import string

# Python baseline
def charset_demo():
    charset = "abcdefghijklmnopqrstuvwxyz"  # FURB156
    result = string.ascii_lowercase
    return charset, result

# Python case 2
def digits_demo():
    digits = "0123456789"  # FURB156
    return digits

# cdef function
cdef str charset_cdef():
    chars = "0123456789"  # FURB156
    return chars

# cpdef function
cpdef str charset_cpdef():
    chars = "abcdefghijklmnopqrstuvwxyz"  # FURB156
    return chars

# cdef class
cdef class CharsetChecker:
    def get_digits(self):
        digits = "0123456789"  # FURB156
        return digits

