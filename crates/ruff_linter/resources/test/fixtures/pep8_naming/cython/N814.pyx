# N814: CamelCase imported as constant (should use CamelCase)

# Python case: CamelCase as UPPERCASE (should fire)
from typing import List as MY_LIST  # N814

# Python case: correct CamelCase (should not fire)
from typing import List as MyList

# Negative case: constants OK as UPPERCASE
from typing import TYPE_CHECKING as TYPE_CHECKING_2

# cdef function with CamelCase import as UPPERCASE
cdef void test_cdef():
    from typing import List as BAD_NAME  # N814
    pass

# cpdef function with CamelCase import as UPPERCASE
cpdef void test_cpdef():
    from typing import List as WRONG_CASE  # N814
    pass

# cdef class method with CamelCase import as UPPERCASE
cdef class TestClass:
    def test_method(self):
        from typing import List as INVALID_NAME  # N814
        pass
