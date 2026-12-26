# hardcoded-password-default in various contexts

# Python baseline
def py_fn(password="secret"):  # S107
    pass

# cdef function
cdef c_fn(password="secret"):  # S107
    pass

# cpdef function
cpdef cp_fn(str password="secret"):  # S107
    pass

# A default on a later parameter, with a different password-like name
cdef c_fn_later(int n, token="secret"):  # S107
    pass

# cdef class with methods
cdef class MyClass:
    def method(self, password="secret"):  # S107
        pass

    cdef c_method(self, password="secret"):  # S107
        pass

    cpdef cp_method(self, str password="secret"):  # S107
        pass

# Negative: an empty default, a non-password name and no default
def ok_fn(password=""):
    pass

cdef ok_c_fn(password="", name="secret", token=None):
    pass

cpdef ok_cp_fn(str password):
    pass
