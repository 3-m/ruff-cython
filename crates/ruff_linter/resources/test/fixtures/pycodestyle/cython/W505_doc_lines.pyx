"""This module docstring is deliberately longer than fifty characters."""  # W505

cimport cython

# This comment is deliberately longer than fifty characters too.
# ^ W505

def documented():
    """This function docstring is deliberately longer than fifty characters."""  # W505
    return 1


class Documented:
    """This class docstring is deliberately longer than fifty characters."""  # W505

    def method(self):
        """This method docstring is deliberately longer than fifty chars."""  # W505
        return 1


cdef int c_documented():
    """This Cython function docstring is deliberately longer than fifty characters."""  # W505
    return 1


cpdef int cp_documented():
    """This cpdef docstring is deliberately longer than fifty characters."""  # W505
    return 1


cdef class CDocumented:
    """This Cython class docstring is deliberately longer than fifty characters."""  # W505

    def method(self):
        """This nested method docstring is deliberately longer than fifty characters."""  # W505
        return 1
