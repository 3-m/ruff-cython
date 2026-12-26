# PLC0206: dict-index-missing-items

# Positive example from docs (should fire)
ORCHESTRA = {
    "violin": "strings",
    "oboe": "woodwind",
    "tuba": "brass",
    "gong": "percussion",
}

for instrument in ORCHESTRA:  # PLC0206
    print(f"{instrument}: {ORCHESTRA[instrument]}")

# cdef function: same pattern
cdef void test_in_cdef():
    cdef dict my_dict = {"a": 1, "b": 2}
    cdef str k
    for k in my_dict:  # PLC0206
        print(my_dict[k])

# cpdef function
cpdef test_in_cpdef():
    my_dict = {"a": 1, "b": 2}
    for k in my_dict:  # PLC0206
        print(my_dict[k])

# cdef class method
cdef class MyClass:
    def test_in_method(self):
        my_dict = {"a": 1, "b": 2}
        for k in my_dict:  # PLC0206
            print(my_dict[k])

# Negative case: different dict
def no_fire_different_dict():
    d1 = {"a": 1}
    d2 = {"b": 2}
    for k in d1:
        print(d2[k])  # no fire (different dict)
