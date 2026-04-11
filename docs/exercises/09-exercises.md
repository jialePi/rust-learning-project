# 09 Exercises: Collections and Strings | 09 练习：集合与字符串

## Learning Goal | 练习目标

These tasks help you work with real data using standard collections.

这些练习帮助你开始用标准集合处理真实数据。

## Core Tasks | 核心任务

1. Store five numbers in a `Vec` and compute the average.
2. Count the frequency of each word in a sentence.
3. Compare `String` and `&str`.

1. 用 `Vec` 存储 5 个数字并求平均值。
2. 统计一句话中每个单词出现的次数。
3. 比较 `String` 和 `&str` 的区别。

## Stretch Task | 挑战题

Explain why you cannot slice a UTF-8 string arbitrarily by byte position, especially with Chinese text.

解释为什么 UTF-8 字符串不能随意按字节位置切片，尤其是处理中文时。

## Hints | 提示

- choose a collection based on access pattern
- treat strings as UTF-8 text, not as naive character arrays
- watch ownership when inserting into maps

提示：

- 根据访问模式选择集合
- 把字符串当作 UTF-8 文本，而不是简单字符数组
- 往 map 里放值时注意所有权
