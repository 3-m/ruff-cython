# not-applicable(cdef): cython error "import * only allowed at module level"
# not-applicable(cpdef): cython error "import * only allowed at module level"
# not-applicable(cdef class): cython error "import * only allowed at module level"

# F406: undefined-local-with-nested-import-star-usage
# F406 requires import * inside a nested function, which triggers Cython error
def f():
    # Cython doesn't allow import * inside functions
    pass

def g():
    from os import path
    return path

# cdef function with nested function
cdef void cdef_nested():
    # nested functions with import * not supported in Cython defs
    pass

# cpdef function - nested functions not supported in cpdef
def cpdef_nested():
    return None

# cdef class with nested function
cdef class MyClass:
    def method_nested(self):
        def nested():
            # Cython doesn't allow import * inside functions
            pass

# Negative case
def no_import_star():
    def nested():
        from os import path
        return path
