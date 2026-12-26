from functools import wraps


def python_function():
    """ """  # D419


cdef void c_function():
    """"""  # D419


cpdef int cp_function():
    """  
    """  # ^ D419


cdef class c_class:
    def method(self):
        """ """  # D419


@wraps
def ignored_function():
    """ """


cdef void documented_function():
    """Return without doing anything."""
