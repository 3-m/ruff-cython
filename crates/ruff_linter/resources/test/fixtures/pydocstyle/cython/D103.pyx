def public_function():  # D103
    pass

# not-applicable(cdef): plain cdef functions are not part of the Python API
cdef void cdef_func():
    pass

cpdef void cpdef_func():  # D103
    pass

# D103 covers module-level functions only: every function defined in a class body is a method
# (D102), and a function nested in a method is private, so D103 never applies inside an
# extension type.
# not-applicable(cdef class): an extension type holds only methods and their nested functions.
cdef class Extension:
    """An extension type."""

    def method(self):
        def nested():
            pass
        return nested

    cpdef c_method(self):
        pass
