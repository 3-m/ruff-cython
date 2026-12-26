# snmp-insecure-version in various contexts

from pysnmp.hlapi import CommunityData

# Python baseline
def py_fn():
    CommunityData("public", mpModel=0)  # S508

# cdef function
cdef void c_fn():
    CommunityData("public", mpModel=0)  # S508

# cpdef function
cpdef void cp_fn():
    CommunityData("public", mpModel=0)  # S508

# cdef class with method
cdef class MyClass:
    def method(self):
        CommunityData("public", mpModel=0)  # S508

# Negative
def ok_fn():
    CommunityData("public", mpModel=2)
