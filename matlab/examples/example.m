% Typical calls with caller-supplied words; these fixed words are for demonstration only.
% Copyright (c) 2026 Kevin J. Rice
word = bitor(bitshift(uint64(hex2dec('81234567')), 32), uint64(hex2dec('89abcdef')));
words = repmat(word, 128, 1);
fprintf('uniform: %.12g\n', ricemath.sampling.uniform_open(words(1)));
fprintf('exponential: %.12g\n', ricemath.sampling.exponential(2, words));
fprintf('normal: %.12g\n', ricemath.sampling.normal(1, 2, words));
fprintf('beta single: %.12g\n', ricemath.sampling.beta(single(2), single(3), words));
fprintf('subset: %.12g %.12g\n', ricemath.sampling.choose_sorted(10, 2, words));
[value, err] = ricemath.sampling.exponential(-1, uint64([]));
fprintf('error: %s (%s), empty=%d\n', err.kind_name, err.field, isempty(value));
