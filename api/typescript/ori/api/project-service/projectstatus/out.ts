import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {AttentionItem, AttentionItem_JsonCodec, AttentionItem_UEBACodec} from '../../AttentionItem'
import {DashboardCounts, DashboardCounts_JsonCodec, DashboardCounts_UEBACodec} from '../../DashboardCounts'
import {DecisionSummary, DecisionSummary_JsonCodec, DecisionSummary_UEBACodec} from '../../DecisionSummary'
import {Event, Event_JsonCodec, Event_UEBACodec} from '../../Event'
import {MoreAttention, MoreAttention_JsonCodec, MoreAttention_UEBACodec} from '../../MoreAttention'
import {ProjectSummary, ProjectSummary_JsonCodec, ProjectSummary_UEBACodec} from '../../ProjectSummary'
import {ReviewGate, ReviewGate_JsonCodec, ReviewGate_UEBACodec} from '../../ReviewGate'
import {TaskSummary, TaskSummary_JsonCodec, TaskSummary_UEBACodec} from '../../TaskSummary'

export class Out implements BaboonGeneratedLatest {
    private readonly _project: string | undefined;
    private readonly _key: string | undefined;
    private readonly _generation: bigint | undefined;
    private readonly _flowStates: Record<string, bigint> | undefined;
    private readonly _counts: DashboardCounts;
    private readonly _countsComplete: boolean;
    private readonly _more: MoreAttention;
    private readonly _decisionsOpen: Array<DecisionSummary>;
    private readonly _blocked: Array<AttentionItem>;
    private readonly _inProgress: Array<AttentionItem>;
    private readonly _needsInput: Array<AttentionItem>;
    private readonly _reviews: Array<ReviewGate> | undefined;
    private readonly _recent: Array<Event>;
    private readonly _lastActivityAt: string | undefined;
    private readonly _items: Array<TaskSummary>;
    private readonly _projects: Array<ProjectSummary>;
    private readonly _priorityItems: Array<TaskSummary>;
    private readonly _nextCursor: string | undefined;

    constructor(project: string | undefined, key: string | undefined, generation: bigint | undefined, flowStates: Record<string, bigint> | undefined, counts: DashboardCounts, countsComplete: boolean, more: MoreAttention, decisionsOpen: Array<DecisionSummary>, blocked: Array<AttentionItem>, inProgress: Array<AttentionItem>, needsInput: Array<AttentionItem>, reviews: Array<ReviewGate> | undefined, recent: Array<Event>, lastActivityAt: string | undefined, items: Array<TaskSummary>, projects: Array<ProjectSummary>, priorityItems: Array<TaskSummary>, nextCursor: string | undefined) {
        this._project = project
        this._key = key
        this._generation = generation
        this._flowStates = flowStates
        this._counts = counts
        this._countsComplete = countsComplete
        this._more = more
        this._decisionsOpen = decisionsOpen
        this._blocked = blocked
        this._inProgress = inProgress
        this._needsInput = needsInput
        this._reviews = reviews
        this._recent = recent
        this._lastActivityAt = lastActivityAt
        this._items = items
        this._projects = projects
        this._priorityItems = priorityItems
        this._nextCursor = nextCursor
    }

    public get project(): string | undefined {
        return this._project;
    }
    public get key(): string | undefined {
        return this._key;
    }
    public get generation(): bigint | undefined {
        return this._generation;
    }
    public get flowStates(): Record<string, bigint> | undefined {
        return this._flowStates;
    }
    public get counts(): DashboardCounts {
        return this._counts;
    }
    public get countsComplete(): boolean {
        return this._countsComplete;
    }
    public get more(): MoreAttention {
        return this._more;
    }
    public get decisionsOpen(): Array<DecisionSummary> {
        return this._decisionsOpen;
    }
    public get blocked(): Array<AttentionItem> {
        return this._blocked;
    }
    public get inProgress(): Array<AttentionItem> {
        return this._inProgress;
    }
    public get needsInput(): Array<AttentionItem> {
        return this._needsInput;
    }
    public get reviews(): Array<ReviewGate> | undefined {
        return this._reviews;
    }
    public get recent(): Array<Event> {
        return this._recent;
    }
    public get lastActivityAt(): string | undefined {
        return this._lastActivityAt;
    }
    public get items(): Array<TaskSummary> {
        return this._items;
    }
    public get projects(): Array<ProjectSummary> {
        return this._projects;
    }
    public get priorityItems(): Array<TaskSummary> {
        return this._priorityItems;
    }
    public get nextCursor(): string | undefined {
        return this._nextCursor;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project !== undefined ? this._project : undefined,
            key: this._key !== undefined ? this._key : undefined,
            generation: this._generation !== undefined ? this._generation : undefined,
            flowStates: this._flowStates !== undefined ? this._flowStates : undefined,
            counts: this._counts,
            countsComplete: this._countsComplete,
            more: this._more,
            decisionsOpen: this._decisionsOpen,
            blocked: this._blocked,
            inProgress: this._inProgress,
            needsInput: this._needsInput,
            reviews: this._reviews !== undefined ? this._reviews : undefined,
            recent: this._recent,
            lastActivityAt: this._lastActivityAt !== undefined ? this._lastActivityAt : undefined,
            items: this._items,
            projects: this._projects,
            priorityItems: this._priorityItems,
            nextCursor: this._nextCursor !== undefined ? this._nextCursor : undefined
        };
    }

    public with(overrides: {project?: string | undefined; key?: string | undefined; generation?: bigint | undefined; flowStates?: Record<string, bigint> | undefined; counts?: DashboardCounts; countsComplete?: boolean; more?: MoreAttention; decisionsOpen?: Array<DecisionSummary>; blocked?: Array<AttentionItem>; inProgress?: Array<AttentionItem>; needsInput?: Array<AttentionItem>; reviews?: Array<ReviewGate> | undefined; recent?: Array<Event>; lastActivityAt?: string | undefined; items?: Array<TaskSummary>; projects?: Array<ProjectSummary>; priorityItems?: Array<TaskSummary>; nextCursor?: string | undefined}): Out {
        return new Out(
            'project' in overrides ? overrides.project! : this._project,
            'key' in overrides ? overrides.key! : this._key,
            'generation' in overrides ? overrides.generation! : this._generation,
            'flowStates' in overrides ? overrides.flowStates! : this._flowStates,
            'counts' in overrides ? overrides.counts! : this._counts,
            'countsComplete' in overrides ? overrides.countsComplete! : this._countsComplete,
            'more' in overrides ? overrides.more! : this._more,
            'decisionsOpen' in overrides ? overrides.decisionsOpen! : this._decisionsOpen,
            'blocked' in overrides ? overrides.blocked! : this._blocked,
            'inProgress' in overrides ? overrides.inProgress! : this._inProgress,
            'needsInput' in overrides ? overrides.needsInput! : this._needsInput,
            'reviews' in overrides ? overrides.reviews! : this._reviews,
            'recent' in overrides ? overrides.recent! : this._recent,
            'lastActivityAt' in overrides ? overrides.lastActivityAt! : this._lastActivityAt,
            'items' in overrides ? overrides.items! : this._items,
            'projects' in overrides ? overrides.projects! : this._projects,
            'priorityItems' in overrides ? overrides.priorityItems! : this._priorityItems,
            'nextCursor' in overrides ? overrides.nextCursor! : this._nextCursor
        );
    }

    public static fromPlain(obj: {project: string | undefined; key: string | undefined; generation: bigint | undefined; flowStates: Record<string, bigint> | undefined; counts: DashboardCounts; countsComplete: boolean; more: MoreAttention; decisionsOpen: Array<DecisionSummary>; blocked: Array<AttentionItem>; inProgress: Array<AttentionItem>; needsInput: Array<AttentionItem>; reviews: Array<ReviewGate> | undefined; recent: Array<Event>; lastActivityAt: string | undefined; items: Array<TaskSummary>; projects: Array<ProjectSummary>; priorityItems: Array<TaskSummary>; nextCursor: string | undefined}): Out {
        return new Out(
            obj.project,
            obj.key,
            obj.generation,
            obj.flowStates,
            obj.counts,
            obj.countsComplete,
            obj.more,
            obj.decisionsOpen,
            obj.blocked,
            obj.inProgress,
            obj.needsInput,
            obj.reviews,
            obj.recent,
            obj.lastActivityAt,
            obj.items,
            obj.projects,
            obj.priorityItems,
            obj.nextCursor
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ProjectService/projectStatus#out'
    public baboonTypeIdentifier() {
        return Out.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Out.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Out.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Out.BaboonMinReaderVersions
    }
    public static jsonCodec(): Out_JsonCodec {
        return Out_JsonCodec.instance
    }
    public static binCodec(): Out_UEBACodec {
        return Out_UEBACodec.instance
    }
}

export class Out_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Out): unknown {
        if (this !== Out_JsonCodec.lazyInstance.value) {
          return Out_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project === undefined ? null : value.project,
            "key": value.key === undefined ? null : value.key,
            "generation": value.generation === undefined ? null : value.generation.toString(),
            "flowStates": value.flowStates === undefined ? null : Object.fromEntries(Object.entries(value.flowStates).map(([k, v]) => [k, v.toString()])),
            "counts": DashboardCounts_JsonCodec.instance.encode(BaboonCodecContext.Default, value.counts),
            "countsComplete": value.countsComplete,
            "more": MoreAttention_JsonCodec.instance.encode(BaboonCodecContext.Default, value.more),
            "decisionsOpen": Array.from(value.decisionsOpen).map(item => DecisionSummary_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "blocked": Array.from(value.blocked).map(item => AttentionItem_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "inProgress": Array.from(value.inProgress).map(item => AttentionItem_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "needsInput": Array.from(value.needsInput).map(item => AttentionItem_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "reviews": value.reviews === undefined ? null : Array.from(value.reviews).map(item => ReviewGate_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "recent": Array.from(value.recent).map(item => Event_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "lastActivityAt": value.lastActivityAt === undefined ? null : value.lastActivityAt,
            "items": Array.from(value.items).map(item => TaskSummary_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "projects": Array.from(value.projects).map(item => ProjectSummary_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "priorityItems": Array.from(value.priorityItems).map(item => TaskSummary_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "nextCursor": value.nextCursor === undefined ? null : value.nextCursor,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Out {
        if (this !== Out_JsonCodec .lazyInstance.value) {
            return Out_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Out (
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["key"] === undefined || obj["key"] === null ? undefined : obj["key"] === undefined || obj["key"] === null ? undefined : obj["key"] as string,
            obj["generation"] === undefined || obj["generation"] === null ? undefined : obj["generation"] === undefined || obj["generation"] === null ? undefined : BaboonInt64.read(obj["generation"], "i64/u64"),
            obj["flowStates"] === undefined || obj["flowStates"] === null ? undefined : obj["flowStates"] === undefined || obj["flowStates"] === null ? undefined : Object.fromEntries(Object.entries(obj["flowStates"] as Record<string, unknown>).map(([k, v]) => [k, BaboonInt64.read(v, "i64/u64")])),
            DashboardCounts_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["counts"]),
            obj["countsComplete"] as boolean,
            MoreAttention_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["more"]),
            (obj["decisionsOpen"] as unknown[]).map(item => DecisionSummary_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["blocked"] as unknown[]).map(item => AttentionItem_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["inProgress"] as unknown[]).map(item => AttentionItem_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["needsInput"] as unknown[]).map(item => AttentionItem_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["reviews"] === undefined || obj["reviews"] === null ? undefined : obj["reviews"] === undefined || obj["reviews"] === null ? undefined : (obj["reviews"] as unknown[]).map(item => ReviewGate_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["recent"] as unknown[]).map(item => Event_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["lastActivityAt"] === undefined || obj["lastActivityAt"] === null ? undefined : obj["lastActivityAt"] === undefined || obj["lastActivityAt"] === null ? undefined : obj["lastActivityAt"] as string,
            (obj["items"] as unknown[]).map(item => TaskSummary_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["projects"] as unknown[]).map(item => ProjectSummary_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["priorityItems"] as unknown[]).map(item => TaskSummary_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ProjectService/projectStatus#out'
    public baboonTypeIdentifier() {
        return Out_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_JsonCodec())
    public static get instance(): Out_JsonCodec {
        return Out_JsonCodec.lazyInstance.value
    }
}

export class Out_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void {
        if (this !== Out_UEBACodec.lazyInstance.value) {
            Out_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.project === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.project);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.key === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.key);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.generation === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.generation);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.flowStates === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                {
                    const entries = Object.entries(value.flowStates);
                    BinTools.writeI32(buffer, entries.length);
                    for (const [k, v] of entries) {
                        BinTools.writeString(buffer, k);
                        BinTools.writeI64(buffer, v);
                    }
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                DashboardCounts_UEBACodec.instance.encode(ctx, value.counts, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.countsComplete);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                MoreAttention_UEBACodec.instance.encode(ctx, value.more, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 5)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.decisionsOpen).length);
            for (const item of value.decisionsOpen) {
                DecisionSummary_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.blocked).length);
            for (const item of value.blocked) {
                AttentionItem_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.inProgress).length);
            for (const item of value.inProgress) {
                AttentionItem_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.needsInput).length);
            for (const item of value.needsInput) {
                AttentionItem_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.reviews === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.reviews).length);
                for (const item of value.reviews) {
                    ReviewGate_UEBACodec.instance.encode(ctx, item, buffer);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.recent).length);
            for (const item of value.recent) {
                Event_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.lastActivityAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.lastActivityAt);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.items).length);
            for (const item of value.items) {
                TaskSummary_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.projects).length);
            for (const item of value.projects) {
                ProjectSummary_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.priorityItems).length);
            for (const item of value.priorityItems) {
                TaskSummary_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.nextCursor === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.nextCursor);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            if (value.key === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.key);
            }
            if (value.generation === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.generation);
            }
            if (value.flowStates === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                {
                    const entries = Object.entries(value.flowStates);
                    BinTools.writeI32(writer, entries.length);
                    for (const [k, v] of entries) {
                        BinTools.writeString(writer, k);
                        BinTools.writeI64(writer, v);
                    }
                }
            }
            DashboardCounts_UEBACodec.instance.encode(ctx, value.counts, writer);
            BinTools.writeBool(writer, value.countsComplete);
            MoreAttention_UEBACodec.instance.encode(ctx, value.more, writer);
            BinTools.writeI32(writer, Array.from(value.decisionsOpen).length);
            for (const item of value.decisionsOpen) {
                DecisionSummary_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.blocked).length);
            for (const item of value.blocked) {
                AttentionItem_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.inProgress).length);
            for (const item of value.inProgress) {
                AttentionItem_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.needsInput).length);
            for (const item of value.needsInput) {
                AttentionItem_UEBACodec.instance.encode(ctx, item, writer);
            }
            if (value.reviews === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.reviews).length);
                for (const item of value.reviews) {
                    ReviewGate_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            BinTools.writeI32(writer, Array.from(value.recent).length);
            for (const item of value.recent) {
                Event_UEBACodec.instance.encode(ctx, item, writer);
            }
            if (value.lastActivityAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.lastActivityAt);
            }
            BinTools.writeI32(writer, Array.from(value.items).length);
            for (const item of value.items) {
                TaskSummary_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.projects).length);
            for (const item of value.projects) {
                ProjectSummary_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.priorityItems).length);
            for (const item of value.priorityItems) {
                TaskSummary_UEBACodec.instance.encode(ctx, item, writer);
            }
            if (value.nextCursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.nextCursor);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out {
        if (this !== Out_UEBACodec .lazyInstance.value) {
            return Out_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 16);
        if (ctx.useIndices && indexCount !== 16) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const key = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const generation = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const flowStates = (BinTools.readByte(reader) === 0 ? undefined : Object.fromEntries(Array.from({ length: BinTools.readI32(reader) }, () => [BinTools.readString(reader), BinTools.readI64(reader)] as const)));
        const counts = DashboardCounts_UEBACodec.instance.decode(ctx, reader);
        const countsComplete = BinTools.readBool(reader);
        const more = MoreAttention_UEBACodec.instance.decode(ctx, reader);
        const decisionsOpen = Array.from({ length: BinTools.readI32(reader) }, () => DecisionSummary_UEBACodec.instance.decode(ctx, reader));
        const blocked = Array.from({ length: BinTools.readI32(reader) }, () => AttentionItem_UEBACodec.instance.decode(ctx, reader));
        const inProgress = Array.from({ length: BinTools.readI32(reader) }, () => AttentionItem_UEBACodec.instance.decode(ctx, reader));
        const needsInput = Array.from({ length: BinTools.readI32(reader) }, () => AttentionItem_UEBACodec.instance.decode(ctx, reader));
        const reviews = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => ReviewGate_UEBACodec.instance.decode(ctx, reader)));
        const recent = Array.from({ length: BinTools.readI32(reader) }, () => Event_UEBACodec.instance.decode(ctx, reader));
        const lastActivityAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const items = Array.from({ length: BinTools.readI32(reader) }, () => TaskSummary_UEBACodec.instance.decode(ctx, reader));
        const projects = Array.from({ length: BinTools.readI32(reader) }, () => ProjectSummary_UEBACodec.instance.decode(ctx, reader));
        const priorityItems = Array.from({ length: BinTools.readI32(reader) }, () => TaskSummary_UEBACodec.instance.decode(ctx, reader));
        const nextCursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new Out(
            project,
            key,
            generation,
            flowStates,
            counts,
            countsComplete,
            more,
            decisionsOpen,
            blocked,
            inProgress,
            needsInput,
            reviews,
            recent,
            lastActivityAt,
            items,
            projects,
            priorityItems,
            nextCursor,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ProjectService/projectStatus#out'
    public baboonTypeIdentifier() {
        return Out_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_UEBACodec())
    public static get instance(): Out_UEBACodec {
        return Out_UEBACodec.lazyInstance.value
    }
}