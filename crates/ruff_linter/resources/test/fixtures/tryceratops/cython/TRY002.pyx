# Test TRY002: raise-vanilla-class

def py_func():
    # Python context - should fire
    raise Exception("error")  # TRY002

# Python baseline: good
def py_custom():
    class CustomError(Exception):
        pass
    raise CustomError()  # silent

cdef void c_func():
    # Cython context: cdef function - should fire  
    raise Exception("error in cdef")  # TRY002

cpdef void cp_func():
    # Cython context: cpdef function - should fire
    raise BaseException("error in cpdef")  # TRY002

cdef class CythonClass:
    def method(self):
        # Cython context: cdef class method - should fire
        raise Exception("error in method")  # TRY002
    
    cdef void c_method(self):
        # Cython context: cdef method - should fire
        raise Exception("error in cdef method")  # TRY002
