# TRY301: raise-within-try

# Python case: raise in try body
def raise_in_try_demo():
    try:
        raise ValueError("error")  # TRY301
    except ValueError:
        pass

# Python baseline: good
def good_raise():
    try:
        pass
    except ValueError:
        raise ValueError("error")  # silent

# Cython case: same pattern in cpdef
cpdef raise_in_try():
    try:
        raise RuntimeError("oops")  # TRY301
    except RuntimeError:
        pass


# Cython cdef function
cdef void c_raise_in_try():
    try:
        raise RuntimeError("oops")  # TRY301
    except RuntimeError:
        pass


# Cython class with def/cdef/cpdef methods
cdef class CythonClass:
    def method_raise_in_try(self):
        try:
            raise RuntimeError("oops")  # TRY301
        except RuntimeError:
            pass
    
    cdef void c_method_raise_in_try(self):
        try:
            raise ValueError("error")  # TRY301
        except ValueError:
            pass
    
    cpdef void cp_method_raise_in_try(self):
        try:
            raise RuntimeError("oops")  # TRY301
        except RuntimeError:
            pass
