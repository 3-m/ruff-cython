# snmp-weak-cryptography in various contexts

from pysnmp.hlapi import UsmUserData

# Python baseline
def py_fn():
    UsmUserData("user")  # S509

# cdef function
cdef void c_fn():
    UsmUserData("user")  # S509

# cpdef function
cpdef void cp_fn():
    UsmUserData("user")  # S509

# cdef class with method
cdef class MyClass:
    def method(self):
        UsmUserData("user")  # S509

# Negative
def ok_fn():
    UsmUserData("user", "auth", "priv")
