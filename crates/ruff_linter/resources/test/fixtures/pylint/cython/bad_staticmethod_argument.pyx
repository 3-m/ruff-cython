cdef class Extension:
    @staticmethod
    def python_method(self):  # PLW0211
        pass

    @staticmethod
    cdef void c_method(cls):  # PLW0211
        pass

    @staticmethod
    def bad_method(self):  # PLW0211
        return 1


# Module-level cdef function (not a static method - rule doesn't apply to module functions)
cdef void module_function(self):
    pass

# not-applicable(cpdef): cython error "static cpdef methods not yet supported"
