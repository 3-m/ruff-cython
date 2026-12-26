# parse_options: {"mode": "cython"}
with template[T]:
    void swap(T& a, T& b)
with template[T, U]:
    int convert(int value):
        return value
with template[T]:
    T value
