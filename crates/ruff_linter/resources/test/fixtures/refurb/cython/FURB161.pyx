# FURB161: bit-count
# Count set bits in binary representation

# Python baseline - should fire
x = bin(123).count("1")  # FURB161
y = bin(0b1111011).count("1")  # FURB161

# cdef function
cdef void cdef_count():
    a = bin(255).count("1")  # FURB161
    b = bin(42).count("1")  # FURB161

# cpdef function
cpdef int cpdef_count():
    return bin(100).count("1")  # FURB161

# cdef class with methods
cdef class BitCounter:
    def def_method(self):
        return bin(200).count("1")  # FURB161
    
    cdef int cdef_method(self):
        return bin(300).count("1")  # FURB161
    
    cpdef int cpdef_method(self):
        return bin(999).count("1")  # FURB161

# Negative case - should not fire
import math
bit_count = math.popcount(123)
ok = (10).bit_count()
