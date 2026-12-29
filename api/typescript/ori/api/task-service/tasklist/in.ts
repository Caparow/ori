import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class In implements BaboonGeneratedLatest {
    private readonly _active: boolean | undefined;
    private readonly _all: boolean | undefined;
    private readonly _attention: string | undefined;
    private readonly _blocking: boolean | undefined;
    private readonly _children: boolean | undefined;
    private readonly _cursor: string | undefined;
    private readonly _desc: string | undefined;
    private readonly _excludeDecisions: boolean | undefined;
    private readonly _flowState: string | undefined;
    private readonly _limit: bigint | undefined;
    private readonly _parent: string | undefined;
    private readonly _project: string | undefined;
    private readonly _projectOrder: Array<string> | undefined;
    private readonly _root: boolean | undefined;
    private readonly _status: string | undefined;
    private readonly _tag: Array<string> | undefined;
    private readonly _task: string | undefined;
    private readonly _text: string | undefined;
    private readonly _title: string | undefined;
    private readonly _treeContext: boolean | undefined;
    private readonly _type: string | undefined;
    private readonly _unassigned: boolean | undefined;
    private readonly _view: string | undefined;
    private readonly _words: string | undefined;
    private readonly _includeStatusHistory: boolean | undefined;

    constructor(active: boolean | undefined, all: boolean | undefined, attention: string | undefined, blocking: boolean | undefined, children: boolean | undefined, cursor: string | undefined, desc: string | undefined, excludeDecisions: boolean | undefined, flowState: string | undefined, limit: bigint | undefined, parent: string | undefined, project: string | undefined, projectOrder: Array<string> | undefined, root: boolean | undefined, status: string | undefined, tag: Array<string> | undefined, task: string | undefined, text: string | undefined, title: string | undefined, treeContext: boolean | undefined, type_: string | undefined, unassigned: boolean | undefined, view: string | undefined, words: string | undefined, includeStatusHistory: boolean | undefined) {
        this._active = active
        this._all = all
        this._attention = attention
        this._blocking = blocking
        this._children = children
        this._cursor = cursor
        this._desc = desc
        this._excludeDecisions = excludeDecisions
        this._flowState = flowState
        this._limit = limit
        this._parent = parent
        this._project = project
        this._projectOrder = projectOrder
        this._root = root
        this._status = status
        this._tag = tag
        this._task = task
        this._text = text
        this._title = title
        this._treeContext = treeContext
        this._type = type_
        this._unassigned = unassigned
        this._view = view
        this._words = words
        this._includeStatusHistory = includeStatusHistory
    }

    public get active(): boolean | undefined {
        return this._active;
    }
    public get all(): boolean | undefined {
        return this._all;
    }
    public get attention(): string | undefined {
        return this._attention;
    }
    public get blocking(): boolean | undefined {
        return this._blocking;
    }
    public get children(): boolean | undefined {
        return this._children;
    }
    public get cursor(): string | undefined {
        return this._cursor;
    }
    public get desc(): string | undefined {
        return this._desc;
    }
    public get excludeDecisions(): boolean | undefined {
        return this._excludeDecisions;
    }
    public get flowState(): string | undefined {
        return this._flowState;
    }
    public get limit(): bigint | undefined {
        return this._limit;
    }
    public get parent(): string | undefined {
        return this._parent;
    }
    public get project(): string | undefined {
        return this._project;
    }
    public get projectOrder(): Array<string> | undefined {
        return this._projectOrder;
    }
    public get root(): boolean | undefined {
        return this._root;
    }
    public get status(): string | undefined {
        return this._status;
    }
    public get tag(): Array<string> | undefined {
        return this._tag;
    }
    public get task(): string | undefined {
        return this._task;
    }
    public get text(): string | undefined {
        return this._text;
    }
    public get title(): string | undefined {
        return this._title;
    }
    public get treeContext(): boolean | undefined {
        return this._treeContext;
    }
    public get type_(): string | undefined {
        return this._type;
    }
    public get unassigned(): boolean | undefined {
        return this._unassigned;
    }
    public get view(): string | undefined {
        return this._view;
    }
    public get words(): string | undefined {
        return this._words;
    }
    public get includeStatusHistory(): boolean | undefined {
        return this._includeStatusHistory;
    }

    public toJSON(): Record<string, unknown> {
        return {
            active: this._active !== undefined ? this._active : undefined,
            all: this._all !== undefined ? this._all : undefined,
            attention: this._attention !== undefined ? this._attention : undefined,
            blocking: this._blocking !== undefined ? this._blocking : undefined,
            children: this._children !== undefined ? this._children : undefined,
            cursor: this._cursor !== undefined ? this._cursor : undefined,
            desc: this._desc !== undefined ? this._desc : undefined,
            excludeDecisions: this._excludeDecisions !== undefined ? this._excludeDecisions : undefined,
            flowState: this._flowState !== undefined ? this._flowState : undefined,
            limit: this._limit !== undefined ? this._limit : undefined,
            parent: this._parent !== undefined ? this._parent : undefined,
            project: this._project !== undefined ? this._project : undefined,
            projectOrder: this._projectOrder !== undefined ? this._projectOrder : undefined,
            root: this._root !== undefined ? this._root : undefined,
            status: this._status !== undefined ? this._status : undefined,
            tag: this._tag !== undefined ? this._tag : undefined,
            task: this._task !== undefined ? this._task : undefined,
            text: this._text !== undefined ? this._text : undefined,
            title: this._title !== undefined ? this._title : undefined,
            treeContext: this._treeContext !== undefined ? this._treeContext : undefined,
            type: this._type !== undefined ? this._type : undefined,
            unassigned: this._unassigned !== undefined ? this._unassigned : undefined,
            view: this._view !== undefined ? this._view : undefined,
            words: this._words !== undefined ? this._words : undefined,
            includeStatusHistory: this._includeStatusHistory !== undefined ? this._includeStatusHistory : undefined
        };
    }

    public with(overrides: {active?: boolean | undefined; all?: boolean | undefined; attention?: string | undefined; blocking?: boolean | undefined; children?: boolean | undefined; cursor?: string | undefined; desc?: string | undefined; excludeDecisions?: boolean | undefined; flowState?: string | undefined; limit?: bigint | undefined; parent?: string | undefined; project?: string | undefined; projectOrder?: Array<string> | undefined; root?: boolean | undefined; status?: string | undefined; tag?: Array<string> | undefined; task?: string | undefined; text?: string | undefined; title?: string | undefined; treeContext?: boolean | undefined; type?: string | undefined; unassigned?: boolean | undefined; view?: string | undefined; words?: string | undefined; includeStatusHistory?: boolean | undefined}): In {
        return new In(
            'active' in overrides ? overrides.active! : this._active,
            'all' in overrides ? overrides.all! : this._all,
            'attention' in overrides ? overrides.attention! : this._attention,
            'blocking' in overrides ? overrides.blocking! : this._blocking,
            'children' in overrides ? overrides.children! : this._children,
            'cursor' in overrides ? overrides.cursor! : this._cursor,
            'desc' in overrides ? overrides.desc! : this._desc,
            'excludeDecisions' in overrides ? overrides.excludeDecisions! : this._excludeDecisions,
            'flowState' in overrides ? overrides.flowState! : this._flowState,
            'limit' in overrides ? overrides.limit! : this._limit,
            'parent' in overrides ? overrides.parent! : this._parent,
            'project' in overrides ? overrides.project! : this._project,
            'projectOrder' in overrides ? overrides.projectOrder! : this._projectOrder,
            'root' in overrides ? overrides.root! : this._root,
            'status' in overrides ? overrides.status! : this._status,
            'tag' in overrides ? overrides.tag! : this._tag,
            'task' in overrides ? overrides.task! : this._task,
            'text' in overrides ? overrides.text! : this._text,
            'title' in overrides ? overrides.title! : this._title,
            'treeContext' in overrides ? overrides.treeContext! : this._treeContext,
            'type' in overrides ? overrides.type! : this._type,
            'unassigned' in overrides ? overrides.unassigned! : this._unassigned,
            'view' in overrides ? overrides.view! : this._view,
            'words' in overrides ? overrides.words! : this._words,
            'includeStatusHistory' in overrides ? overrides.includeStatusHistory! : this._includeStatusHistory
        );
    }

    public static fromPlain(obj: {active: boolean | undefined; all: boolean | undefined; attention: string | undefined; blocking: boolean | undefined; children: boolean | undefined; cursor: string | undefined; desc: string | undefined; excludeDecisions: boolean | undefined; flowState: string | undefined; limit: bigint | undefined; parent: string | undefined; project: string | undefined; projectOrder: Array<string> | undefined; root: boolean | undefined; status: string | undefined; tag: Array<string> | undefined; task: string | undefined; text: string | undefined; title: string | undefined; treeContext: boolean | undefined; type: string | undefined; unassigned: boolean | undefined; view: string | undefined; words: string | undefined; includeStatusHistory: boolean | undefined}): In {
        return new In(
            obj.active,
            obj.all,
            obj.attention,
            obj.blocking,
            obj.children,
            obj.cursor,
            obj.desc,
            obj.excludeDecisions,
            obj.flowState,
            obj.limit,
            obj.parent,
            obj.project,
            obj.projectOrder,
            obj.root,
            obj.status,
            obj.tag,
            obj.task,
            obj.text,
            obj.title,
            obj.treeContext,
            obj.type,
            obj.unassigned,
            obj.view,
            obj.words,
            obj.includeStatusHistory
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskList#in'
    public baboonTypeIdentifier() {
        return In.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return In.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return In.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return In.BaboonMinReaderVersions
    }
    public static jsonCodec(): In_JsonCodec {
        return In_JsonCodec.instance
    }
    public static binCodec(): In_UEBACodec {
        return In_UEBACodec.instance
    }
}

export class In_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: In): unknown {
        if (this !== In_JsonCodec.lazyInstance.value) {
          return In_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "active": value.active === undefined ? null : value.active,
            "all": value.all === undefined ? null : value.all,
            "attention": value.attention === undefined ? null : value.attention,
            "blocking": value.blocking === undefined ? null : value.blocking,
            "children": value.children === undefined ? null : value.children,
            "cursor": value.cursor === undefined ? null : value.cursor,
            "desc": value.desc === undefined ? null : value.desc,
            "excludeDecisions": value.excludeDecisions === undefined ? null : value.excludeDecisions,
            "flowState": value.flowState === undefined ? null : value.flowState,
            "limit": value.limit === undefined ? null : value.limit.toString(),
            "parent": value.parent === undefined ? null : value.parent,
            "project": value.project === undefined ? null : value.project,
            "projectOrder": value.projectOrder === undefined ? null : Array.from(value.projectOrder),
            "root": value.root === undefined ? null : value.root,
            "status": value.status === undefined ? null : value.status,
            "tag": value.tag === undefined ? null : Array.from(value.tag),
            "task": value.task === undefined ? null : value.task,
            "text": value.text === undefined ? null : value.text,
            "title": value.title === undefined ? null : value.title,
            "treeContext": value.treeContext === undefined ? null : value.treeContext,
            "type": value.type_ === undefined ? null : value.type_,
            "unassigned": value.unassigned === undefined ? null : value.unassigned,
            "view": value.view === undefined ? null : value.view,
            "words": value.words === undefined ? null : value.words,
            "includeStatusHistory": value.includeStatusHistory === undefined ? null : value.includeStatusHistory,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["active"] === undefined || obj["active"] === null ? undefined : obj["active"] === undefined || obj["active"] === null ? undefined : obj["active"] as boolean,
            obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] as boolean,
            obj["attention"] === undefined || obj["attention"] === null ? undefined : obj["attention"] === undefined || obj["attention"] === null ? undefined : obj["attention"] as string,
            obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] as boolean,
            obj["children"] === undefined || obj["children"] === null ? undefined : obj["children"] === undefined || obj["children"] === null ? undefined : obj["children"] as boolean,
            obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] as string,
            obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] as string,
            obj["excludeDecisions"] === undefined || obj["excludeDecisions"] === null ? undefined : obj["excludeDecisions"] === undefined || obj["excludeDecisions"] === null ? undefined : obj["excludeDecisions"] as boolean,
            obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] as string,
            obj["limit"] === undefined || obj["limit"] === null ? undefined : obj["limit"] === undefined || obj["limit"] === null ? undefined : BaboonInt64.read(obj["limit"], "i64/u64"),
            obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] as string,
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["projectOrder"] === undefined || obj["projectOrder"] === null ? undefined : obj["projectOrder"] === undefined || obj["projectOrder"] === null ? undefined : (obj["projectOrder"] as unknown[]).map(item => item as string),
            obj["root"] === undefined || obj["root"] === null ? undefined : obj["root"] === undefined || obj["root"] === null ? undefined : obj["root"] as boolean,
            obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] as string,
            obj["tag"] === undefined || obj["tag"] === null ? undefined : obj["tag"] === undefined || obj["tag"] === null ? undefined : (obj["tag"] as unknown[]).map(item => item as string),
            obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] as string,
            obj["text"] === undefined || obj["text"] === null ? undefined : obj["text"] === undefined || obj["text"] === null ? undefined : obj["text"] as string,
            obj["title"] === undefined || obj["title"] === null ? undefined : obj["title"] === undefined || obj["title"] === null ? undefined : obj["title"] as string,
            obj["treeContext"] === undefined || obj["treeContext"] === null ? undefined : obj["treeContext"] === undefined || obj["treeContext"] === null ? undefined : obj["treeContext"] as boolean,
            obj["type"] === undefined || obj["type"] === null ? undefined : obj["type"] === undefined || obj["type"] === null ? undefined : obj["type"] as string,
            obj["unassigned"] === undefined || obj["unassigned"] === null ? undefined : obj["unassigned"] === undefined || obj["unassigned"] === null ? undefined : obj["unassigned"] as boolean,
            obj["view"] === undefined || obj["view"] === null ? undefined : obj["view"] === undefined || obj["view"] === null ? undefined : obj["view"] as string,
            obj["words"] === undefined || obj["words"] === null ? undefined : obj["words"] === undefined || obj["words"] === null ? undefined : obj["words"] as string,
            obj["includeStatusHistory"] === undefined || obj["includeStatusHistory"] === null ? undefined : obj["includeStatusHistory"] === undefined || obj["includeStatusHistory"] === null ? undefined : obj["includeStatusHistory"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskList#in'
    public baboonTypeIdentifier() {
        return In_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_JsonCodec())
    public static get instance(): In_JsonCodec {
        return In_JsonCodec.lazyInstance.value
    }
}

export class In_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void {
        if (this !== In_UEBACodec.lazyInstance.value) {
            In_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.active === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.active);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.all === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.all);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.attention === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.attention);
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
                if (value.blocking === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.blocking);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.children === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.children);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.cursor === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.cursor);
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
                if (value.desc === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.desc);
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
                if (value.excludeDecisions === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.excludeDecisions);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.flowState === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.flowState);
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
                if (value.limit === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.limit);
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
                if (value.parent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parent);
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
                if (value.projectOrder === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.projectOrder).length);
                for (const item of value.projectOrder) {
                    BinTools.writeString(buffer, item);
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
                if (value.root === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.root);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.status === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.status);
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
                if (value.tag === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tag).length);
                for (const item of value.tag) {
                    BinTools.writeString(buffer, item);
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
                if (value.task === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.task);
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
                if (value.text === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.text);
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
                if (value.title === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.title);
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
                if (value.treeContext === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.treeContext);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.type_ === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.type_);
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
                if (value.unassigned === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.unassigned);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.view === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.view);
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
                if (value.words === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.words);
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
                if (value.includeStatusHistory === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.includeStatusHistory);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.active === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.active);
            }
            if (value.all === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.all);
            }
            if (value.attention === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.attention);
            }
            if (value.blocking === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.blocking);
            }
            if (value.children === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.children);
            }
            if (value.cursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.cursor);
            }
            if (value.desc === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.desc);
            }
            if (value.excludeDecisions === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.excludeDecisions);
            }
            if (value.flowState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.flowState);
            }
            if (value.limit === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.limit);
            }
            if (value.parent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parent);
            }
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            if (value.projectOrder === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.projectOrder).length);
                for (const item of value.projectOrder) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.root === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.root);
            }
            if (value.status === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.status);
            }
            if (value.tag === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tag).length);
                for (const item of value.tag) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.task === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.task);
            }
            if (value.text === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.text);
            }
            if (value.title === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.title);
            }
            if (value.treeContext === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.treeContext);
            }
            if (value.type_ === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.type_);
            }
            if (value.unassigned === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.unassigned);
            }
            if (value.view === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.view);
            }
            if (value.words === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.words);
            }
            if (value.includeStatusHistory === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.includeStatusHistory);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 25);
        if (ctx.useIndices && indexCount !== 25) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const active = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const all = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const attention = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const blocking = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const children = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const cursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const desc = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const excludeDecisions = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const flowState = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const limit = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const parent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const projectOrder = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const root = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const status = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const tag = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const task = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const text = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const title = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const treeContext = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const type_ = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const unassigned = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const view = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const words = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const includeStatusHistory = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        return new In(
            active,
            all,
            attention,
            blocking,
            children,
            cursor,
            desc,
            excludeDecisions,
            flowState,
            limit,
            parent,
            project,
            projectOrder,
            root,
            status,
            tag,
            task,
            text,
            title,
            treeContext,
            type_,
            unassigned,
            view,
            words,
            includeStatusHistory,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskList#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}