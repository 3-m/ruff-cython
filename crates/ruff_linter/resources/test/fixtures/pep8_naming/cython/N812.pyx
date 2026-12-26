# N812: Lowercase imported as non-lowercase (should use lowercase)

# Python case: lowercase renamed to CamelCase (should fire)
from collections import namedtuple as NamedTuple  # N812

# Python case: correct lowercase (should not fire)
from collections import namedtuple as my_namedtuple

# Negative case: constants OK as UPPERCASE
from typing import TYPE_CHECKING as TYPE_CHECKING_2

# cdef function with lowercase import as CamelCase
cdef void test_cdef():
    from collections import namedtuple as BadName  # N812
    pass

# cpdef function with lowercase import as CamelCase
cpdef void test_cpdef():
    from collections import namedtuple as WrongCase  # N812
    pass

# cdef class method with lowercase import as CamelCase
cdef class TestClass:
    def test_method(self):
        from collections import namedtuple as InvalidName  # N812
        pass
