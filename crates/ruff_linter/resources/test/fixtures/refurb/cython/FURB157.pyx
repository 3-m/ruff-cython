# FURB157: verbose-decimal-constructor
from decimal import Decimal

# Python baseline - should fire
Decimal("0")  # FURB157
Decimal(float("Infinity"))  # FURB157

# cdef function
cdef void cdef_decimal():
    d1 = Decimal("42")  # FURB157
    d2 = Decimal("-10")  # FURB157

# cpdef function
cpdef object cpdef_decimal():
    result = Decimal("100")  # FURB157
    return result

# cdef class with methods
cdef class DecimalClass:
    def def_method(self):
        val = Decimal("5")  # FURB157
        return val
    
    cdef object cdef_method(self):
        return Decimal("15")  # FURB157
    
    cpdef void cpdef_method(self):
        x = Decimal("99")  # FURB157

# Negative case - should not fire
correct = Decimal(0)
inf_val = Decimal("Infinity")
ok = Decimal(42)
