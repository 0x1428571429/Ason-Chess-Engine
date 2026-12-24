"""Builds paper-{zh,en}.html. Figures in the tables come from bench.csv."""
import csv, collections, os, sys
charts, out, fonts = sys.argv[1:4]
R = collections.defaultdict(list); H = collections.defaultdict(list)
for r in csv.DictReader(open(charts + '/bench.csv')):
    k = r['engine'], int(r['players']); R[k].append(float(r['seconds'])); H[k].append(r['boardhash'])
sizes = sorted({k[1] for k in R})
def f(x): return f'{x:.4f}' if x < 0.1 else f'{x:.3f}' if x < 1 else f'{x:.1f}'
rows = ''
for n in sizes:
    a, b = R['rust', n], R['bbp', n]; same = sum(x == y for x, y in zip(H['rust', n], H['bbp', n]))
    rows += f'<tr><td>{n}</td><td>{len(a)}</td><td>{f(max(a))}</td><td>{f(max(b))}</td><td>{max(b)/max(a):.1f}</td><td>{b[0]/a[0]:.1f}</td><td>{same}/{len(a)}</td></tr>'
total = sum(len(R['rust', n]) for n in sizes)
S = {n: (max(R['rust', n]), max(R['bbp', n])) for n in sizes}
T = sum(R['rust', 1000]), sum(R['bbp', 1000])
assert total == 51
M = {}
for r in csv.DictReader(open(charts + '/bench.csv')):
    k = r['engine'], int(r['players']); M[k] = max(M.get(k, 0), float(r['peak_mb']))
mrows = ''.join(f'<tr><td>{n}</td><td>{M["rust",n]:.1f}</td><td>{M["bbp",n]:.1f}</td><td>{M["bbp",n]/M["rust",n]:.1f}</td></tr>' for n in sizes)
refs = '''<ol class="refs">
<li>FIDE. <i>FIDE Handbook</i>, C.04.3: FIDE (Dutch) System.</li>
<li>FIDE. <i>FIDE Handbook</i>, C.04.7: Accelerated Pairings (Baku Acceleration).</li>
<li>J. Edmonds. Paths, trees, and flowers. <i>Canadian Journal of Mathematics</i>, 17:449–467, 1965.</li>
<li>J. Edmonds. Maximum matching and a polyhedron with 0,1-vertices. <i>Journal of Research of the National Bureau of Standards</i>, 69B:125–130, 1965.</li>
<li>Z. Galil. Efficient algorithms for finding maximum matching in graphs. <i>ACM Computing Surveys</i>, 18(1):23–38, 1986.</li>
<li>J. Bierema. bbpPairings: a Swiss-system chess tournament engine. github.com/BieremaBoyzProgramming/bbpPairings.</li>
<li>Ason-Chess-Engine. Source code, test cases and measurements. github.com/0x1428571429/Ason-Chess-Engine.</li>
</ol>'''
def fig(name, label, cap): return f'<figure><img src="{charts}/{name}-light.svg"><figcaption><b>{label}</b> {cap}</figcaption></figure>'
def table(label, cap, head, body): return f'<figure class="t"><figcaption><b>{label}</b> {cap}</figcaption><table><thead><tr>{"".join(f"<th>{h}</th>" for h in head)}</tr></thead><tbody>{body}</tbody></table></figure>'
eqW = '<div class="eq"><span><i>w</i>(<i>e</i>) = Σ<sub><i>k</i>=1..<i>m</i></sub> <i>c<sub>k</sub></i>(<i>e</i>) · 2<sup><i>b<sub>k</sub></i></sup></span><span>(1)</span></div>'
eqM = '<div class="eq"><span><i>M</i>* = arg max<sub><i>M</i></sub> Σ<sub><i>e</i>∈<i>M</i></sub> <i>w</i>(<i>e</i>)</span><span>(2)</span></div>'
eqB = '<div class="eq"><span><i>B</i> = 3 + 11<i>s</i> + 2<i>g</i> + 2 min(<i>r</i>, 2)(<i>s</i> + <i>g</i>)</span><span>(3)</span></div>'
eqD = '<div class="eq"><span><i>u<sub>i</sub></i> + <i>u<sub>j</sub></i> + Σ<sub><i>B</i>∋<i>i</i>,<i>j</i></sub> <i>z<sub>B</sub></i> ≥ 2<i>w<sub>ij</sub></i></span><span>(4)</span></div>'

zh = dict(lang='zh-CN', title='Ason-Chess-Engine：基于增量最大权匹配的<br>FIDE 荷兰制瑞士制编排引擎', by='Ason Chess Manager 项目', date='2026 年 12 月 · 初稿',
abs='摘要', abstract=f'''瑞士制赛事的编排须在多项具有严格优先级的准则约束下，为每一轮确定对阵与执棋颜色。本文介绍 Ason-Chess-Engine，一个实现 FIDE 荷兰制（C.04.3）的开源编排引擎。该引擎将全部准则按优先级编码为每个可能对阵的单一整数权重，从而把编排问题转化为一般图上的最大权匹配问题，并以增量式 Edmonds 带花树算法求解：相邻两次求解之间保留匹配与对偶变量，仅对受影响的顶点重新搜索。在 64 至 2000 人、共 {total} 轮的实验中，本引擎的编排结果与开源引擎 bbpPairings 完全一致，且每一轮用时均更短；以各规模下用时最长的一轮计，加速比为 2.9 至 7.3；进程峰值内存亦均较低，1000 人时为 19.7 MB，而 bbpPairings 为 129.9 MB。在另行进行的 9999 场模拟赛事（63538 轮）中，两者的对阵与颜色全部一致。此外，依据规则条文独立编写的核对程序对 60000 场小型模拟赛事（268472 轮）进行了检验，未发现差异。''',
kw='<b>关键词：</b>瑞士制；荷兰制；赛事编排；最大权匹配；带花树算法；WebAssembly', body=f'''
<h2>1　引言</h2>
<p>瑞士制是国际象棋公开赛最常用的赛制：参赛者不被淘汰，每一轮由积分相同或相近的棋手对阵，且任意两名棋手至多相遇一次。国际棋联（FIDE）在《FIDE 手册》C.04.3 中规定了荷兰制的编排准则 [1]。这些准则包括禁止重复对阵、颜色限制、轮空资格、升降组以及同分组内的交换次序，彼此之间存在严格的优先级。</p>
<p>由于高优先级准则不得为低优先级准则让步，且局部选择会影响后续分组能否完成编排，逐组试探的方法难以保证结果最优。bbpPairings [6] 采用的方法是将准则编码为边权，并求解最大权匹配。Ason-Chess-Engine 由该引擎的荷兰制部分移植而来，以 Rust 重新实现，并采用了不同的权重表示与匹配求解器。</p>
<p>本文的主要内容如下：（1）说明准则到定宽整数权重的编码方式；（2）给出一种在权重变化后可继续求解的最大权匹配算法；（3）报告与 bbpPairings 的性能对比及一致性验证结果。</p>
<h2>2　问题描述</h2>
<p>设一轮中待编排的棋手集合为 <i>V</i>，|<i>V</i>| = <i>n</i>。以棋手为顶点，在满足绝对准则（未曾交手、颜色不冲突、未被禁止对阵）的两名棋手之间连边，得到图 <i>G</i> = (<i>V</i>, <i>E</i>)。一次编排对应 <i>G</i> 的一个匹配 <i>M</i>；当 <i>n</i> 为奇数时，恰有一名具备轮空资格的棋手未被匹配。荷兰制要求在所有可行编排中，按准则的优先级依次取优，即求解一个字典序优化问题。</p>
<h2>3　方法</h2>
<h3>3.1　准则的权重编码</h3>
<p>设准则按优先级由高到低对应 <i>m</i> 个字段，<i>c<sub>k</sub></i>(<i>e</i>) 为对阵 <i>e</i> 在第 <i>k</i> 个字段上的取值，<i>b<sub>k</sub></i> 为该字段的起始位。边权定义为</p>{eqW}
<p>各字段的位宽按其在一个匹配中可能取得的总和预留，因而求和时低位字段不会向高位进位。于是最大化权重之和等价于按优先级依次最大化各字段，字典序问题化为单一目标的最大权匹配：</p>{eqM}
<p>字段由高到低依次为：（a）全体棋手能够完成编排及轮空资格；（b）当前分组与下一分组中的配对数及所涉积分；（c）轮空者的未赛局数；（d）四项颜色准则；（e）最近两轮的降组与升组情况；（f）用于确定组内次序的保留位。</p>
<p>设 <i>s</i> 为表示最大同分组人数所需的位数，<i>g</i> 为表示各同分组人数所需位数之和，<i>r</i> 为已完成的轮数，则权重的总位宽为</p>{eqB}
<p>1000 人赛事第 6 轮的实测位宽为 537 位。引擎根据位宽在编译期生成的若干种定宽整数中选取最窄的一种，避免了任意精度整数的动态内存分配。</p>
<h3>3.2　逐组编排</h3>
<p>引擎首先对全体棋手求解一次匹配，以判定可行性并确定轮空者的积分。随后自最高分组起逐组处理。每一分组依次执行以下步骤：确定可在本组配对的降组棋手；确定其对手；在同分组的剩余棋手中，确定上下半区之间的交换；最后按次序确定各对阵。每一步均通过修改少量边权并重新求解完成，已确定的对阵以边权固定。未能配对的棋手降入下一分组。</p>
<h3>3.3　增量式最大权匹配</h3>
<p>求解器基于 Edmonds 带花树算法的原始—对偶形式 [3–5]。记 <i>u<sub>i</sub></i> 为顶点对偶变量，<i>z<sub>B</sub></i> 为花 <i>B</i> 的对偶变量，求解过程保持</p>{eqD}
<p>且匹配边均取等号。当未匹配顶点的对偶变量全部为零时，由互补松弛条件可知匹配最优。</p>
<p>逐组编排需要对权重仅有局部差异的图反复求解。为此，求解器在两次求解之间保留匹配、花结构与对偶变量。修改边 (<i>i</i>, <i>j</i>) 的权重时，仅拆解包含 <i>i</i> 或 <i>j</i> 的花，并在必要时调整一个顶点的对偶变量以恢复约束 (4)。下一次求解只需从因此失配的顶点出发各生长一棵搜索树，而无需从空匹配重新开始。</p>
<h3>3.4　权重的紧凑存储</h3>
<p>历史记录相同的棋手具有相同的权重高位，因此不同的高位取值远少于对阵数。引擎将每个权重存为 8 字节：低 40 位直接存储，其余 24 位为索引，指向由互异高位组成的表。<i>n</i> 名棋手的权重矩阵因而占用 8<i>n</i><sup>2</sup> 字节，与权重的总位宽无关；搜索过程仅为各外层顶点保留最紧的边，不再存储逐节点的稠密矩阵。</p>
<h2>4　实现</h2>
<p>引擎以 Rust 编写，不依赖第三方库，默认构建中不含 unsafe 代码。同一套代码可编译为桌面平台的本地代码，亦可编译为 WebAssembly 在浏览器中运行；计算均在本地完成。引擎的输入为各棋手的历史对局、缺席名单、禁止对阵、加速编排的虚拟分 [2] 以及计分方式，不涉及棋手姓名。相同输入始终产生相同输出。</p>
<h2>5　实验</h2>
<h3>5.1　实验设置</h3>
<p>对比对象为 bbpPairings，即本引擎移植所依据的 C++ 引擎。实验在一台 Linux x86-64 虚拟机上进行（Intel Xeon 2.1 GHz，4 个虚拟核心，引擎仅使用一个），均为发布构建，每次只运行一个引擎。每种规模以固定随机种子模拟一场赛事：64 至 500 人各 9 轮，1000 人 11 轮，2000 人取 11 轮中的前 4 轮。两个引擎处理相同的赛事历史，每轮计时一次，内存取进程峰值常驻内存。逐轮数据见 [7]。</p>
<h3>5.2　结果</h3>
<p>表 1 汇总了各规模的结果。两者在全部 {total} 轮中的编排结果一致，且本引擎在每一轮中用时均更短。内存结果见表 2。</p>
{table('表 1','各规模下用时最长一轮的耗时与加速比',['人数','轮数','本引擎/s','bbpPairings/s','加速比','首轮加速比','结果一致'],rows)}
{fig('rounds','图 1','1000 人规模下各轮用时')}
<p>图 1 给出 1000 人规模下的逐轮用时。本引擎自第 6 轮起稳定在 5.1 至 5.4 s，bbpPairings 在第 5 轮达到峰值 35.9 s。11 轮的编排总用时分别为 {T[0]:.1f} s 与 {T[1]:.1f} s（图 2），相差 {T[1]/T[0]:.1f} 倍。</p>
{fig('event','图 2','1000 人、11 轮赛事的编排总用时')}
{fig('speedup','图 3','用时最长一轮相对 bbpPairings 的加速比')}
{fig('first','图 4','首轮相对 bbpPairings 的加速比')}
<p>首轮的加速比介于 5.4 倍（64 人）与 38.8 倍（2000 人）之间（图 4）。用时最长一轮的加速比随人数增加而上升，由 2.9 倍增至 7.3 倍（图 3）。</p>
{table('表 2','进程峰值内存',['人数','本引擎/MB','bbpPairings/MB','倍数'],mrows)}
{fig('memory','图 5','各规模下的进程峰值内存（MB）')}
<p>各规模下本引擎的峰值内存均较低，且差距随人数增加而扩大（图 5）。编译为 WebAssembly 时，1000 人赛事用时最长的一轮为 13.1 s，模块线性内存为 12.6 MB；后者与本地进程峰值内存的统计口径不同，二者不可直接比较。WebAssembly 模块大小为 1.2 MB，经 gzip 压缩后为 356 KB。</p>
<h2>6　正确性验证</h2>
<p>验证分为两类，结果见表 3。第一类以 bbpPairings 为基准，模拟赛事包含轮空、缺席、弃权、禁止对阵与加速编排等情形。第二类不依赖任何其他编排软件：依据 C.04.3 条文独立编写的核对程序枚举各分组的全部候选编排，依次按准则 C1 至 C21 及第 3、4 条规定的生成次序比较，并按第 5 条分配颜色。该程序用于 2 至 12 人的模拟赛事。</p>
{table('表 3','一致性验证结果',['验证方式','赛事数','轮数','差异'],'<tr><td>与 bbpPairings 逐轮对比</td><td>9999</td><td>63538</td><td>0</td></tr><tr><td>规则核对程序（2–12 人）</td><td>60000</td><td>268472</td><td>0</td></tr>')}
<p>此外，引擎附带 498 个公开测试用例，每个给出一个轮次前的赛事局面及应有的对阵：其中 486 个（12 人以内）的预期结果由规则核对程序给出并与 bbpPairings 一致，其余 12 个（30 至 140 人）以 bbpPairings 为准。对于加速编排的轮次，对比的内容为对阵与颜色，不含台次：bbpPairings 按实际积分排列台次，本引擎则按含虚拟分的编排分排列。</p>
<h2>7　局限性</h2>
<p>（1）依据条文的独立核对仅覆盖 2 至 12 人的赛事；更大规模的验证以 bbpPairings 为基准，而本引擎移植自该项目，无法完全排除两者存在相同误读的可能。（2）性能数据来自单台虚拟机，每轮仅计时一次，未给出方差；2000 人规模仅测量前 4 轮。（3）验证过程中发现一处缺陷：在 10000 场模拟赛事中，有一场使 0.4.1 版无法终止，同一输入亦使 bbpPairings 异常退出。原因是降组棋手之间残留的前一分组权重超出字段位宽；该缺陷已修正，修正后的结果与规则核对程序一致。（4）权重矩阵的规模仍随人数的平方增长。（5）本引擎未获 FIDE 认可或认证。</p>
<h2>8　结论</h2>
<p>本文介绍了一个以增量式最大权匹配实现 FIDE 荷兰制的编排引擎。将准则编码为定宽整数权重，使编排问题可由单一目标的匹配算法精确求解；在求解之间保留对偶变量，则避免了逐组编排中的重复计算。实验表明，该引擎在保持与 bbpPairings 结果一致的同时缩短了编排用时并降低了内存占用。源代码以 Apache License 2.0 发布。</p>
<h2>参考文献</h2>''')

en = dict(lang='en', title='Ason-Chess-Engine: FIDE Dutch Swiss Pairing<br>by Incremental Maximum Weight Matching', by='The Ason Chess Manager Project', date='December 2026 · Draft',
abs='Abstract', abstract=f'''Pairing a round of a Swiss-system tournament requires choosing opponents and colours under many criteria in strict order of priority. This paper describes Ason-Chess-Engine, an open-source engine that implements the FIDE Dutch system (C.04.3). The engine encodes all criteria, in order of priority, in a single integer weight for each possible pair, which reduces pairing to maximum weight matching in a general graph. The matching is computed by an incremental form of Edmonds' blossom algorithm that retains the matching and the dual variables between successive solves and searches again only from the vertices affected. In experiments over {total} rounds with 64 to 2000 players, the pairings were identical to those of the open-source engine bbpPairings, and every round was computed faster; for the slowest round of each field size the speed-up was between 2.9 and 7.3. Peak memory was also lower at every size: 19.7 MB against 129.9 MB with 1000 players. In a separate comparison over 9999 simulated tournaments (63538 rounds), all pairings and colours were identical. A checker written independently from the text of the rules found no differences in 60000 small simulated tournaments (268472 rounds).''',
kw='<b>Keywords:</b> Swiss system; Dutch system; tournament pairing; maximum weight matching; blossom algorithm; WebAssembly', body=f'''
<h2>1&ensp;Introduction</h2>
<p>The Swiss system is the usual format of open chess tournaments. No player is eliminated; in each round, players with equal or similar scores meet, and no two players meet more than once. The International Chess Federation (FIDE) specifies the pairing criteria of the Dutch system in section C.04.3 of its Handbook [1]. They cover repeated pairings, colour restrictions, eligibility for the bye, floats between score groups, and the order of exchanges within a group, and they stand in strict order of priority.</p>
<p>A criterion of higher priority may never be sacrificed to one of lower priority, and a local choice can prevent a later score group from being paired. Trial and error group by group therefore does not readily guarantee an optimal result. bbpPairings [6] instead encodes the criteria as edge weights and solves a maximum weight matching problem. Ason-Chess-Engine is ported from the Dutch-system part of that engine. It is a new implementation in Rust with a different representation of weights and a different matching solver.</p>
<p>This paper (1) describes the encoding of the criteria in fixed-width integer weights; (2) presents a maximum weight matching algorithm that can resume after the weights change; and (3) reports performance and agreement in comparison with bbpPairings.</p>
<h2>2&ensp;Problem Statement</h2>
<p>Let <i>V</i> be the set of players to be paired in a round, with |<i>V</i>| = <i>n</i>. Let <i>G</i> = (<i>V</i>, <i>E</i>) be the graph in which two players are joined by an edge if they satisfy the absolute criteria: they have not met, their colour requirements do not conflict, and their pairing is not forbidden. A pairing of the round is a matching <i>M</i> in <i>G</i>; if <i>n</i> is odd, exactly one player eligible for the bye remains unmatched. The Dutch system asks for the feasible pairing that is best by each criterion in turn, which is a lexicographic optimisation problem.</p>
<h2>3&ensp;Method</h2>
<h3>3.1&ensp;Encoding the criteria</h3>
<p>Let the criteria correspond to <i>m</i> fields in descending order of priority, let <i>c<sub>k</sub></i>(<i>e</i>) be the value of field <i>k</i> for the pair <i>e</i>, and let <i>b<sub>k</sub></i> be the position of its lowest bit. The weight of an edge is</p>{eqW}
<p>Each field is wide enough for the largest sum it can reach over a matching, so that no field carries into the one above. Maximising the total weight is then equivalent to maximising the fields in order of priority, and the lexicographic problem becomes a matching problem with a single objective:</p>{eqM}
<p>From the highest to the lowest, the fields represent (a) completion of the round and eligibility for the bye; (b) the number of pairs, and the scores involved, in the current bracket and the next; (c) the unplayed games of the player receiving the bye; (d) four colour criteria; (e) downfloats and upfloats in the last two rounds; and (f) bits reserved for the order of pairs within a bracket.</p>
<p>Let <i>s</i> be the number of bits needed for the size of the largest score group, <i>g</i> the sum of the bits needed for the size of each score group, and <i>r</i> the number of rounds completed. The total width of a weight is</p>{eqB}
<p>bits. For round 6 of a tournament with 1000 players the measured width was 537 bits. The engine selects the narrowest sufficient type from several fixed-width integer types generated at compile time, which avoids the dynamic allocation of arbitrary-precision integers.</p>
<h3>3.2&ensp;Pairing by brackets</h3>
<p>The engine first solves one matching over all players, which establishes feasibility and the score of the player receiving the bye. It then processes the brackets from the highest score downwards. In each bracket it determines, in this order, which players moved down from above can be paired; their opponents; the exchanges between the upper and lower halves of the remaining players; and the individual pairs. Each step modifies a small number of weights and solves again. Pairs already decided are fixed through their weights, and players left unpaired move down to the next bracket.</p>
<h3>3.3&ensp;Incremental maximum weight matching</h3>
<p>The solver follows the primal–dual form of Edmonds' blossom algorithm [3–5]. With a dual variable <i>u<sub>i</sub></i> for each vertex and <i>z<sub>B</sub></i> for each blossom <i>B</i>, it maintains</p>{eqD}
<p>with equality on matched edges. When every unmatched vertex has a dual variable of zero, complementary slackness implies that the matching is optimal.</p>
<p>Pairing by brackets solves a long sequence of problems whose weights differ only locally. The solver therefore retains the matching, the blossoms and the dual variables from one solve to the next. When the weight of an edge (<i>i</i>, <i>j</i>) changes, only the blossoms containing <i>i</i> or <i>j</i> are dissolved, and one dual variable is adjusted if necessary to restore (4). The next solve grows one search tree from each vertex that has lost its partner, instead of starting from an empty matching.</p>
<h3>3.4&ensp;Compact storage of weights</h3>
<p>Players with identical records have identical high-order parts in their weights, so the distinct high-order parts are far fewer than the pairs. The engine stores each weight in 8 bytes: the low 40 bits are kept in place, and the other 24 bits are an index into a table of the distinct high-order parts. The weight matrix for <i>n</i> players therefore occupies 8<i>n</i><sup>2</sup> bytes, regardless of the width of the weights. The search retains only the tightest edges of each outer vertex instead of a dense matrix with a row for each node.</p>
<h2>4&ensp;Implementation</h2>
<p>The engine is written in Rust without third-party libraries, and its default build contains no unsafe code. The same source compiles to native code for desktop platforms and to WebAssembly for web browsers; all computation is local. The input consists of the previous rounds of each player, absences, forbidden pairs, the virtual points of accelerated pairings [2] and the point system. Players' names are not required. Identical input always yields identical output.</p>
<h2>5&ensp;Experiments</h2>
<h3>5.1&ensp;Setup</h3>
<p>The engine is compared with bbpPairings, the C++ engine from which it is ported, on a Linux x86-64 virtual machine (Intel Xeon, 2.1 GHz, 4 virtual cores, of which the engines use one), with release builds and one engine running at a time. One tournament was simulated for each field size from a fixed seed: 9 rounds for 64 to 500 players, 11 for 1000, and the first 4 of 11 for 2000. Each round was timed once; memory is the peak resident size of the process. The measurements for every round are available in [7].</p>
<h3>5.2&ensp;Results</h3>
<p>Table 1 summarises the results. The pairings were identical in all {total} rounds, and this engine was faster in each of them. Memory is given in Table 2.</p>
{table('Table 1.','Time of the slowest round and speed-up, by field size',['Players','Rounds','This engine (s)','bbpPairings (s)','Speed-up','Speed-up, round 1','Identical'],rows)}
{fig('rounds','Figure 1.','Time per round with 1000 players')}
<p>Figure 1 shows the time per round with 1000 players. From round 6 onwards this engine remained between 5.1 and 5.4 s; bbpPairings reached a maximum of 35.9 s in round 5. The total pairing time over 11 rounds was {T[0]:.1f} s and {T[1]:.1f} s respectively (Figure 2), a factor of {T[1]/T[0]:.1f}.</p>
{fig('event','Figure 2.','Total pairing time of an 11-round tournament with 1000 players')}
{fig('speedup','Figure 3.','Speed-up over bbpPairings in the slowest round, by number of players')}
{fig('first','Figure 4.','Speed-up over bbpPairings in the first round, by number of players')}
<p>In the first round the speed-up ranged from 5.4 with 64 players to 38.8 with 2000 (Figure 4). In the slowest round it rose with the number of players, from 2.9 to 7.3 (Figure 3).</p>
{table('Table 2.','Peak memory of the process',['Players','This engine (MB)','bbpPairings (MB)','Ratio'],mrows)}
{fig('memory','Figure 5.','Peak memory of the process (MB), by number of players')}
<p>This engine used less memory at every size, and the difference widened with the number of players (Figure 5). Compiled to WebAssembly, its slowest round with 1000 players took 13.1 s with 12.6 MB of linear memory; the latter is not comparable with the peak memory of a native process. The WebAssembly module is 1.2 MB, or 356 KB compressed with gzip.</p>
<h2>6&ensp;Verification</h2>
<p>Table 3 gives the results of the verification. Two kinds of procedure were used. The first takes bbpPairings as its reference; its simulated tournaments include byes, absences, forfeits, forbidden pairs and accelerated pairings. The second uses no other pairing program. A checker written independently from the text of C.04.3 enumerates every candidate pairing of each bracket, compares the candidates by criteria C1 to C21 and then by the order of generation in Articles 3 and 4, and allocates colours by Article 5. It was applied to simulated tournaments of 2 to 12 players.</p>
{table('Table 3.','Results of verification',['Procedure','Tournaments','Rounds','Differences'],'<tr><td>Round-by-round comparison with bbpPairings</td><td>9999</td><td>63538</td><td>0</td></tr><tr><td>Rules checker (2–12 players)</td><td>60000</td><td>268472</td><td>0</td></tr>')}
<p>In addition, the engine is distributed with 498 test cases, each giving a tournament before a round and the pairing that must follow: for 486 of them (up to 12 players) the expected pairing comes from the rules checker and agrees with bbpPairings, and for the other 12 (30 to 140 players) it comes from bbpPairings. For accelerated rounds the comparison covers pairs and colours but not the order of boards: bbpPairings orders boards by actual points, whereas this engine orders them by pairing score, including virtual points.</p>
<h2>7&ensp;Limitations</h2>
<p>(1) The independent check against the text of the rules covers only tournaments of 2 to 12 players. Larger ones were verified against bbpPairings, from which this engine is ported, so a misreading common to both cannot be fully excluded. (2) The performance data come from a single virtual machine, with one measurement per round and no estimate of variance; with 2000 players only the first 4 rounds were measured. (3) Verification revealed a defect: one of 10000 simulated tournaments caused version 0.4.1 not to terminate, and the same input caused bbpPairings to crash. Weights between players moved down, left over from an earlier bracket, had exceeded the width of a field. The defect has been corrected, and the corrected result agrees with the rules checker. (4) The weight matrix still grows with the square of the number of players. (5) The engine has not been endorsed or certified by FIDE.</p>
<h2>8&ensp;Conclusion</h2>
<p>This paper has described a pairing engine that implements the FIDE Dutch system by incremental maximum weight matching. Encoding the criteria in fixed-width integer weights allows the pairing to be computed exactly by a matching algorithm with a single objective, and retaining the dual variables between solves avoids repeated work when pairing by brackets. In the experiments the engine reproduced the pairings of bbpPairings in less time and with less memory. The source code is released under the Apache License 2.0.</p>
<h2>References</h2>''')

css = '''@page{size:A4;margin:19mm 16mm 18mm}
*{box-sizing:border-box}body{margin:0;font:9.2pt/1.38 "STIX Two Text","Noto Serif SC",serif;color:#000;text-align:justify;hyphens:auto}
:lang(zh-CN) body,body.zh{font-size:9.3pt;line-height:1.62;hyphens:none}
header{text-align:center;margin-bottom:6mm}h1{font-size:17pt;line-height:1.35;margin:2mm 0 4mm;font-weight:700}
.by{font-size:11pt}.date{font-size:9.5pt;margin-top:1mm}
.abs{margin:0 11mm 6mm;font-size:9pt;line-height:1.5}.abs h2{text-align:center;font-size:10pt;margin:0 0 1.5mm}.abs p{margin:0 0 1.5mm;text-indent:0}
main{columns:2;column-gap:7mm}h2{font-size:11pt;margin:4.2mm 0 1.6mm;break-after:avoid;text-align:left}h3{font-size:9.8pt;margin:3mm 0 1.2mm;break-after:avoid;text-align:left}
main>h2:first-child{margin-top:0}p{margin:0;text-indent:1.4em;orphans:2;widows:2}.zh p{text-indent:2em}.zh .abs p,.abs p{text-indent:0}h2+p,h3+p,.eq+p{text-indent:0}.zh h2+p,.zh h3+p{text-indent:2em}
.eq{display:flex;justify-content:space-between;margin:2mm 0 2mm 8mm;break-inside:avoid;font-size:10pt;font-family:"STIX Two Text"}
figure{margin:3.4mm 0;break-inside:avoid}img{width:100%;display:block}figcaption{font-size:8.4pt;text-align:center;margin-top:1mm;line-height:1.35}
.t figcaption{margin:0 0 1.2mm}table{width:100%;border-collapse:collapse;font-size:7.7pt;line-height:1.35;border-top:1.1pt solid;border-bottom:1.1pt solid}
th{font-weight:600;border-bottom:.6pt solid;padding:1mm .7mm;vertical-align:bottom}td{padding:.7mm;}th,td{text-align:center}td:first-child,th:first-child{text-align:left}
.refs{margin:0;padding-left:5.5mm;font-size:8.3pt;line-height:1.4;text-align:left}.refs li{margin-bottom:.8mm}.refs li::marker{content:"[" counter(list-item) "] "}'''
for code, d in (('zh', zh), ('en', en)):
    links = ''.join(f'<link rel="stylesheet" href="{fonts}/{x}.css">' for x in ['stix-two-text/400','stix-two-text/400-italic','stix-two-text/600','stix-two-text/700','stix-two-text/700-italic','noto-serif-sc/400','noto-serif-sc/600','noto-serif-sc/700'])
    open(f'{out}/paper-{code}.html','w').write(f'<!DOCTYPE html><html lang="{d["lang"]}"><meta charset="utf-8"><title>{d["title"].replace("<br>"," ")}</title>{links}<style>{css}</style><body class="{code}"><header><h1>{d["title"]}</h1><div class="by">{d["by"]}</div><div class="date">{d["date"]}</div></header><section class="abs"><h2>{d["abs"]}</h2><p>{d["abstract"]}</p><p>{d["kw"]}</p></section><main>{d["body"]}{refs}</main></body></html>')
