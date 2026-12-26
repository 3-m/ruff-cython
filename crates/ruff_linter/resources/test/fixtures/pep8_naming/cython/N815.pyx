# N815: Mixed-case variable in class scope (should use lowercase or UPPERCASE)

# Python case: mixedCase in class (should fire)
class MyClass:
    myVariable = 1  # N815
    anotherMixed = 2  # N815

# Python case: correct all-lowercase (should not fire)
class CorrectClass:
    lowercase_var = 1
    another_var = 2

# Negative case: UPPERCASE constants OK
class ClassWithConsts:
    CONSTANT = 1
    ANOTHER_CONST = 2

# cdef function with nested class - should fire for class attributes
cdef void cdef_func():
    class LocalClass:
        myAttribute = 1  # N815
        ok_var = 2
    pass

# cpdef function cannot have nested classes (closure limitation)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# cdef class with mixed case attributes - should fire
cdef class CythonClass:
    cdef int myAttribute  # N815
    cdef public int anotherBad  # N815
    cdef readonly int readonlyAttribute  # N815
    
    def setup(self):
        pass

# Another cdef class
cdef class AnotherCython:
    cdef int ok_var

    # Declarations in a `cdef:` block and assignments in the class body are checked too
    cdef:
        int blockAttribute  # N815
        int ok_block_attribute

    pyAttribute = 1  # N815

    cdef void method(self):
        pass
    
    cpdef int cpdef_method(self):
        return self.ok_var

# Negative case: the fields of an extension type declared in C are named by its C definition
cdef extern from *:
    cdef class external_module.External [object ExternalObject]:
        cdef int foreignField


cdef class Callbacks:
    cdef int (*badCallback)(int)  # N815
    cdef int (*good_callback)(int)
    cdef int *goodMethod(self)  # no diagnostic: a function returning a pointer


cdef extern from *:
    cdef class external_module.Callbacks [object CallbackObject]:
        cdef int (*foreignCallback)(int)  # no diagnostic
