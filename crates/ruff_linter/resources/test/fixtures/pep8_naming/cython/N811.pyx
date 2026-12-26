# N811: Constant imported as non-constant (should use UPPERCASE)

# Python case: constant as lowercase (should fire)
from typing import TYPE_CHECKING as type_checking  # N811

# Python case: correct UPPERCASE (should not fire)
from typing import TYPE_CHECKING as TYPE_CHECKING_2

# Negative case: non-constant name OK
from typing import List as MyList

# cdef function with constant import as lowercase
cdef void test_cdef():
    from typing import TYPE_CHECKING as bad_name  # N811
    pass

# cpdef function with constant import as lowercase
cpdef void test_cpdef():
    from typing import TYPE_CHECKING as wrong  # N811
    pass

# cdef class method with constant import as lowercase
cdef class TestClass:
    def test_method(self):
        from typing import TYPE_CHECKING as invalid  # N811
        pass
