def foo():
    pass

# SIM105: suppressible-exception
def test_sim105():
    try:  # SIM105
        foo()
    except ValueError:
        pass

# Cython cpdef context
cpdef void test_sim105_cpdef():
    try:  # SIM105
        foo()
    except ValueError:
        pass

# Cython cdef context
cdef void cython_test_sim105():
    try:  # SIM105
        foo()
    except ValueError:
        pass

# Cython cdef class context
cdef class TestClass:
    def method(self):
        try:  # SIM105
            foo()
        except ValueError:
            pass

# Cython context with exception variable (OK, has semantics)
def test_sim105_with_var():
    try:
        foo()
    except ValueError as e:
        print(e)  # Has semantics, should not flag

# The Cython-only `except T, target:` form assigns to `target`, which `contextlib.suppress` would drop
def test_sim105_cython_target(c):
    try:
        foo()
    except ValueError, c[0]:
        pass

cdef void cython_test_sim105_cython_target(list c):
    try:
        foo()
    except ValueError, c[0]:
        pass

# A plain name after the comma is just an unused binding, like `as e`
def test_sim105_name_after_comma():
    try:  # SIM105
        foo()
    except ValueError, e:
        pass
