# hardcoded-password-string in various contexts

# Python baseline
def py_fn():
    password = "secret"  # S105

# cdef function
cdef void c_fn():
    password = "secret"  # S105

# cpdef function
cpdef void cp_fn():
    password = "secret"  # S105

# cdef class with method
cdef class MyClass:
    def method(self):
        password = "secret"  # S105

# C declarations with an initializer
cdef str module_password = "secret"  # S105

cdef char *module_pointer_token = "secret"  # S105

cdef str module_safe = "secret"

cdef str module_empty_password = ""

cdef void c_decl_fn():
    cdef str password = "secret"  # S105
    cdef str safe = "secret"
    cdef:
        str token = "secret"  # S105
        str secret = "secret", other = "secret"  # S105
        str empty_secret = ""

cpdef void cp_decl_fn():
    cdef str secret = "secret"  # S105

# A `cdef class` attribute can't have an initializer, so this covers a local in a method.
cdef class DeclClass:
    cdef str password

    def method(self):
        cdef str passwd = "secret"  # S105

# Negative
def ok_fn():
    safe = "secret"
