# call-with-shell-equals-true in various contexts

def shell_call(*, shell):
    pass

# Python baseline
def py_fn():
    shell_call(shell=True)  # S604

# cdef function
cdef void c_fn():
    shell_call(shell=True)  # S604

# cpdef function
cpdef void cp_fn():
    shell_call(shell=True)  # S604

# cdef class with method
cdef class MyClass:
    def method(self):
        shell_call(shell=True)  # S604

# Negative
def ok_fn():
    shell_call(shell=False)
