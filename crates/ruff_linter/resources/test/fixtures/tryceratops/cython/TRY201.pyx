# Test TRY201: verbose-raise

class MyException(Exception):
    pass

def py_verbose_raise():
    # Python context - should fire
    try:
        pass
    except MyException as e:
        raise e  # TRY201

# Python baseline: good
def py_good_raise():
    try:
        pass
    except MyException:
        raise  # silent

cdef void c_verbose_raise():
    # Cython context: cdef function
    try:
        pass
    except MyException as e:
        raise e  # TRY201

cpdef void cp_verbose_raise():
    # Cython context: cpdef function
    try:
        pass
    except MyException as e:
        raise e  # TRY201

cdef class CythonClass:
    def method_verbose_raise(self):
        # Cython context: cdef class method
        try:
            pass
        except MyException as exc:
            raise exc  # TRY201
    
    cdef void c_method(self):
        try:
            pass
        except MyException as e:
            raise e  # TRY201
