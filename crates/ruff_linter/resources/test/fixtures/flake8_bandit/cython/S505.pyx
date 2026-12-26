# weak-cryptographic-key in various contexts

from cryptography.hazmat.primitives.asymmetric import rsa

# Python baseline
def py_fn():
    rsa.generate_private_key(public_exponent=65537, key_size=1024)  # S505

# cdef function
cdef void c_fn():
    rsa.generate_private_key(public_exponent=65537, key_size=1024)  # S505

# cpdef function
cpdef void cp_fn():
    rsa.generate_private_key(public_exponent=65537, key_size=1024)  # S505

# cdef class with method
cdef class MyClass:
    def method(self):
        rsa.generate_private_key(public_exponent=65537, key_size=1024)  # S505

# Negative
def ok_fn():
    rsa.generate_private_key(public_exponent=65537, key_size=2048)
