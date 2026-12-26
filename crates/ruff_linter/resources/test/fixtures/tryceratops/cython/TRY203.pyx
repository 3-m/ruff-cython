# Test TRY203: useless-try-except

def something():
    pass

def py_useless_bare_raise():
    # Python context - should fire
    try:
        something()
    except Exception:  # TRY203
        raise

# Python baseline: good
def py_good_except():
    try:
        something()
    except Exception as e:
        print(e)  # silent

cdef void c_useless_bare_raise():
    # Cython context: cdef function
    try:
        something()
    except Exception:  # TRY203
        raise

cdef class CythonClass:
    def method_useless_raise(self):
        # Cython context: cdef class method
        try:
            something()
        except ValueError:  # TRY203
            raise
    
    cdef void c_method_useless_raise(self):
        try:
            something()
        except RuntimeError:  # TRY203
            raise
    
    cpdef void cp_method_useless_raise(self):
        # Cython context: cpdef method
        try:
            something()
        except Exception:  # TRY203
            raise

# The Cython-only `except T, target:` form assigns to `target` before re-raising,
# so the handler is not useless
def cython_target_assignment(c):
    try:
        something()
    except ValueError, c[0]:
        raise

# A plain name after the comma is an unused binding
def name_after_comma():
    try:
        something()
    except ValueError, e:  # TRY203
        raise
