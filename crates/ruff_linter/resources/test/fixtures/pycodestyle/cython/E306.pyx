# E306: blank-lines-before-nested-definition
def a():
    x = 1
    def b():  # E306
        pass


def c():
    x = 1

    def d():
        pass


# cdef function version - can only nest def, not cdef
cdef int cdef_a():
    x = 1
    def nested_b():  # E306
        pass


cdef int cdef_c():
    x = 1

    def nested_d():
        pass


# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# cdef class with nested functions in methods
cdef class MyClass:
    def method_a(self):
        x = 1
        def nested_b():  # E306
            pass

    def method_c(self):
        x = 1

        def nested_d():
            pass
