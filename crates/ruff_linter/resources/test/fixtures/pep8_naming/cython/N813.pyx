# N813: CamelCase imported as lowercase (should use CamelCase)

# Python case: CamelCase as lowercase (should fire)
from typing import List as list_type  # N813

# Python case: correct CamelCase (should not fire)
from typing import List as MyList

# Negative case: constants OK as UPPERCASE
from typing import TYPE_CHECKING as TYPE_CHECKING_2

# cdef function with CamelCase import as lowercase
cdef void test_cdef():
    from typing import List as bad_name  # N813
    pass

# cpdef function with CamelCase import as lowercase
cpdef void test_cpdef():
    from typing import List as wrong_case  # N813
    pass

# cdef class method with CamelCase import as lowercase
cdef class TestClass:
    def test_method(self):
        from typing import List as invalid_name  # N813
        pass
