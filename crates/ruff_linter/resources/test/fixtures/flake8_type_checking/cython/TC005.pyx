from typing import TYPE_CHECKING

# Empty TYPE_CHECKING block (should fire on the pass statement)
if TYPE_CHECKING:
    pass  # TC005

# Python negative case: non-empty block
if TYPE_CHECKING:
    x: int = 5

# In a cdef function
cdef void test_empty_type_checking():
    if TYPE_CHECKING:
        pass  # TC005

# In a cpdef function
cpdef void test_empty_type_checking_cpdef():
    if TYPE_CHECKING:
        pass  # TC005

# In a cdef class  
cdef class EmptyTypeCheckingTest:
    def method(self):
        if TYPE_CHECKING:
            pass  # TC005
