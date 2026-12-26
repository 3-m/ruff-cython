# paramiko-call in various contexts

import paramiko

# Python baseline
def py_fn():
    paramiko.exec_command("ls")  # S601

# cdef function
cdef void c_fn():
    paramiko.exec_command("ls")  # S601

# cpdef function
cpdef void cp_fn():
    paramiko.exec_command("ls")  # S601

# cdef class with method
cdef class MyClass:
    def method(self):
        paramiko.exec_command("ls")  # S601

# Negative
def ok_fn():
    x = 1
