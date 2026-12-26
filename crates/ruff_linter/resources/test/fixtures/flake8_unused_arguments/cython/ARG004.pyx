# Static method with unused argument - should trigger
class MyClass:
    @staticmethod
    def staticmethod_func(x):  # ARG004
        print("Hello")

# not-applicable(cpdef): cython error "static cpdef methods not yet supported"

# Cdef class with staticmethod
cdef class CythonClass:
    @staticmethod
    def staticmethod_func(x):  # ARG004
        print("Hello from staticmethod")

    @staticmethod
    cdef void c_staticmethod_func(int x):  # ARG004
        print("Hello from c staticmethod")
