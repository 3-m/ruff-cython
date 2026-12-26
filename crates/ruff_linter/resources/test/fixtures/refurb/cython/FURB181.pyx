# FURB181: hashlib-digest-hex
# Use hexdigest() instead of digest().hex()

from hashlib import sha512, sha256

# Python baseline - should fire
h = sha512(b"data").digest().hex()  # FURB181
h2 = sha256(b"test").digest().hex()  # FURB181

# cdef function
cdef void cdef_hash():
    result1 = sha512(b"test").digest().hex()  # FURB181
    result2 = sha256(b"data").digest().hex()  # FURB181

# cpdef function
cpdef str cpdef_hash(bytes data):
    return sha512(data).digest().hex()  # FURB181

# cdef class with methods
cdef class Hasher:
    def def_method(self):
        return sha512(b"hello").digest().hex()  # FURB181
    
    cdef str cdef_method(self, bytes data):
        return sha512(data).digest().hex()  # FURB181
    
    cpdef str cpdef_method(self, bytes data):
        return sha256(data).digest().hex()  # FURB181

# Negative case - should not fire
correct = sha512(b"data").hexdigest()
ok = sha256(b"test").hexdigest()
