import decimal
from decimal import Decimal

# Python case - should fire
val = Decimal(0.0)  # RUF032
val = Decimal(10.0)  # RUF032
val = Decimal(-10.0)  # RUF032

# Cython cdef function - should fire
cdef void cdef_decimal():
    val = Decimal(0.0)  # RUF032
    val = Decimal(10.0)  # RUF032

# Cython cpdef function - should fire
cpdef void cpdef_decimal():
    val = Decimal(0.0)  # RUF032
    val = Decimal(10.0)  # RUF032

# Cython class method - should fire
cdef class CythonClass:
    def method(self):
        val = Decimal(0.0)  # RUF032
        val = Decimal(10.0)  # RUF032

# Okay - should not fire
val = Decimal(0)
val = Decimal(10)
val = Decimal("0.0")
val = Decimal("10.0")

a = 10.0
val = Decimal(a)
