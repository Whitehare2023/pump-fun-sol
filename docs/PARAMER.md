# 参数设置

用户可以设置的参数：

- 代币的发行量
- 达到的目标
- initVirtualQuoteReserves
- initVirtualBaseReserves

需要根据发行量和目标来给用户推荐 initVirtualQuoteReserves 和 initVirtualBaseReserves 参数。

假设 $initVirtualQuoteReserves = x_0$ 和 $initVirtualBaseReserves = y_0$，代币的总发行量为 $s$，需要达到的目标为 $t$，上池子过程损耗的费用 $f$，已知 $s$ ， $t$ 和 $f$，求解合适 $x_0$ 和 $y_0$，有：
$$
x_0 y_0 = k \tag{1}
$$
当达到目标 $t$ 时有：
$$
(x_0 + t)y_1 = k \tag{2}
$$
联立方程 (1) 和 (2) 得：
$$
\begin{align}
x_0 y_0 &= (x_0 + t)y_1 \\
y_1 &= \frac{(x_0 y_0)}{x_0 + t}
\end{align}
$$
如果 bonding curve 上的最终价格和在 raydium 的初始价格相当，则有：4_108_418   3_818_029    2_822_305
$$
\begin{align}
\frac{x_0 + t}{y_1} &= \frac{t - f}{s - (y_0 - y_1)} \\
\frac{x_0 + t}{\frac{(x_0 y_0)}{x_0 + t}} &= \frac{t - f}{s - (y_0 - \frac{(x_0 y_0)}{x_0 + t})} \\
\frac{(x_0 + t)^2}{x_0 y_0} &= \frac{t  - f}{s - (y_0 - \frac{(x_0 y_0)}{x_0 + t})}
\end{align}
$$
如果让 $y_0 = \alpha s$，那么就有：
$$
\begin{align}
\frac{(x_0 + t)^2}{x_0 \alpha s} &= \frac{t - f}{s - \left(\alpha s - \frac{\alpha x_0 s}{x_0 + t}\right)} \\
\frac{(x_0 + t)^2}{x_0 \alpha s} &= \frac{t - f}{s (1 - \alpha) + \frac{\alpha x_0 s}{x_0 + t}} \\
(x_0 + t)^2 (s (1 - \alpha) + \frac{\alpha x_0 s}{x_0 + t}) &= (t - f) x_0 \alpha s \\
(x_0 + t)^2 s (1 - \alpha) + (x_0 + t)^2 \frac{\alpha x_0 s}{x_0 + t} &= (t - f) x_0 \alpha s \\
(x_0 + t)^2 s (1 - \alpha) + (x_0 + t) \alpha x_0 s &= (t - f) x_0 \alpha s \\
s (1 - \alpha) (x_0^2 + 2x_0 t + t^2) + \alpha x_0 s (x_0 + t) &= \alpha (t - f) x_0 s \\
s (1 - \alpha) (x_0^2 + 2x_0 t + t^2) + \alpha x_0^2 s + \alpha x_0 t s &= \alpha t x_0 s - \alpha f x_0 s \\
s (1 - \alpha) x_0^2 + 2 s (1 - \alpha) x_0 t + s (1 - \alpha) t^2 + \alpha s x_0^2 + \alpha s x_0 t &= \alpha s x_0 t - \alpha s x_0 f \\
s (1 - \alpha) x_0^2 + \alpha s x_0^2 + 2 s (1 - \alpha) x_0 t + \alpha s x_0 t + s (1 - \alpha) t^2 &= \alpha s x_0 t - \alpha s x_0 f \\
s x_0^2 + s x_0 t (2 (1 - \alpha) + \alpha) + s t^2 (1 - \alpha) &= \alpha s x_0 t - \alpha s x_0 f \\
s x_0^2 + s x_0 t (2 - \alpha) + s t^2 (1 - \alpha) &= \alpha s x_0 t - \alpha s x_0 f  \\
x_0^2 + x_0 t (2 - \alpha) + t^2 (1 - \alpha) &= \alpha t x_0 - \alpha f x_0 \\
x_0^2 + x_0 t (2 - \alpha) + t^2 (1 - \alpha) - \alpha t x_0 + \alpha f x_0 &= 0 \\
x_0^2 + x_0(2t - 2\alpha t + \alpha f) + t^2 (1 - \alpha) &= 0
\end{align}
$$
对于：
$$
x_0^2 + x_0 (2t - 2\alpha t + \alpha f) + t^2 (1 - \alpha) = 0
$$
二次方程的求根公式为：
$$
x_0 = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
$$
因此，方程的解为：
$$
x_0 = \frac{-[2t(1 - \alpha) + \alpha f] \pm \sqrt{[2t(1 - \alpha) + \alpha f]^2 - 4 \cdot t^2 (1 - \alpha)}}{2}
$$
代入相关前提条件计算出 x_0。
