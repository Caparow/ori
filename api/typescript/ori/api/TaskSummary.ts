import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Continuation, Continuation_JsonCodec, Continuation_UEBACodec} from './Continuation'
import {TaskRef, TaskRef_JsonCodec, TaskRef_UEBACodec} from './TaskRef'
import {TaskStatusHistory, TaskStatusHistory_JsonCodec, TaskStatusHistory_UEBACodec} from './TaskStatusHistory'

export class TaskSummary implements BaboonGeneratedLatest {
    private readonly _lens: string | undefined;
    private readonly _verdict: string | undefined;
    private readonly _revisionReviewed: string | undefined;
    private readonly _project: string;
    private readonly _id: string;
    private readonly _parent: string | undefined;
    private readonly _type: string;
    private readonly _title: string;
    private readonly _tags: Array<string>;
    private readonly _status: string;
    private readonly _revision: bigint;
    private readonly _archived: boolean;
    private readonly _hasChildren: boolean;
    private readonly _childDone: bigint;
    private readonly _childTotal: bigint;
    private readonly _desc: string | undefined;
    private readonly _needsInput: boolean;
    private readonly _next: string | undefined;
    private readonly _reason: string | undefined;
    private readonly _recordedAt: string | undefined;
    private readonly _root: TaskRef | undefined;
    private readonly _ancestors: Array<TaskRef> | undefined;
    private readonly _ancestorsOmitted: bigint | undefined;
    private readonly _findingKind: string | undefined;
    private readonly _blocking: boolean | undefined;
    private readonly _affected: string | undefined;
    private readonly _severity: string | undefined;
    private readonly _assignee: string | undefined;
    private readonly _blocks: Array<string> | undefined;
    private readonly _blocksCount: bigint | undefined;
    private readonly _disposition: string | undefined;
    private readonly _context: boolean;
    private readonly _continuations: Array<Continuation> | undefined;
    private readonly _flowState: string | undefined;
    private readonly _waitKey: string | undefined;
    private readonly _statusHistory: TaskStatusHistory | undefined;

    constructor(lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, project: string, id: string, parent: string | undefined, type_: string, title: string, tags: Array<string>, status: string, revision: bigint, archived: boolean, hasChildren: boolean, childDone: bigint, childTotal: bigint, desc: string | undefined, needsInput: boolean, next: string | undefined, reason: string | undefined, recordedAt: string | undefined, root: TaskRef | undefined, ancestors: Array<TaskRef> | undefined, ancestorsOmitted: bigint | undefined, findingKind: string | undefined, blocking: boolean | undefined, affected: string | undefined, severity: string | undefined, assignee: string | undefined, blocks: Array<string> | undefined, blocksCount: bigint | undefined, disposition: string | undefined, context: boolean, continuations: Array<Continuation> | undefined, flowState: string | undefined, waitKey: string | undefined, statusHistory: TaskStatusHistory | undefined) {
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._project = project
        this._id = id
        this._parent = parent
        this._type = type_
        this._title = title
        this._tags = tags
        this._status = status
        this._revision = revision
        this._archived = archived
        this._hasChildren = hasChildren
        this._childDone = childDone
        this._childTotal = childTotal
        this._desc = desc
        this._needsInput = needsInput
        this._next = next
        this._reason = reason
        this._recordedAt = recordedAt
        this._root = root
        this._ancestors = ancestors
        this._ancestorsOmitted = ancestorsOmitted
        this._findingKind = findingKind
        this._blocking = blocking
        this._affected = affected
        this._severity = severity
        this._assignee = assignee
        this._blocks = blocks
        this._blocksCount = blocksCount
        this._disposition = disposition
        this._context = context
        this._continuations = continuations
        this._flowState = flowState
        this._waitKey = waitKey
        this._statusHistory = statusHistory
    }

    public get lens(): string | undefined {
        return this._lens;
    }
    public get verdict(): string | undefined {
        return this._verdict;
    }
    public get revisionReviewed(): string | undefined {
        return this._revisionReviewed;
    }
    public get project(): string {
        return this._project;
    }
    public get id(): string {
        return this._id;
    }
    public get parent(): string | undefined {
        return this._parent;
    }
    public get type_(): string {
        return this._type;
    }
    public get title(): string {
        return this._title;
    }
    public get tags(): Array<string> {
        return this._tags;
    }
    public get status(): string {
        return this._status;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get archived(): boolean {
        return this._archived;
    }
    public get hasChildren(): boolean {
        return this._hasChildren;
    }
    public get childDone(): bigint {
        return this._childDone;
    }
    public get childTotal(): bigint {
        return this._childTotal;
    }
    public get desc(): string | undefined {
        return this._desc;
    }
    public get needsInput(): boolean {
        return this._needsInput;
    }
    public get next(): string | undefined {
        return this._next;
    }
    public get reason(): string | undefined {
        return this._reason;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }
    public get root(): TaskRef | undefined {
        return this._root;
    }
    public get ancestors(): Array<TaskRef> | undefined {
        return this._ancestors;
    }
    public get ancestorsOmitted(): bigint | undefined {
        return this._ancestorsOmitted;
    }
    public get findingKind(): string | undefined {
        return this._findingKind;
    }
    public get blocking(): boolean | undefined {
        return this._blocking;
    }
    public get affected(): string | undefined {
        return this._affected;
    }
    public get severity(): string | undefined {
        return this._severity;
    }
    public get assignee(): string | undefined {
        return this._assignee;
    }
    public get blocks(): Array<string> | undefined {
        return this._blocks;
    }
    public get blocksCount(): bigint | undefined {
        return this._blocksCount;
    }
    public get disposition(): string | undefined {
        return this._disposition;
    }
    public get context(): boolean {
        return this._context;
    }
    public get continuations(): Array<Continuation> | undefined {
        return this._continuations;
    }
    public get flowState(): string | undefined {
        return this._flowState;
    }
    public get waitKey(): string | undefined {
        return this._waitKey;
    }
    public get statusHistory(): TaskStatusHistory | undefined {
        return this._statusHistory;
    }

    public toJSON(): Record<string, unknown> {
        return {
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            project: this._project,
            id: this._id,
            parent: this._parent !== undefined ? this._parent : undefined,
            type: this._type,
            title: this._title,
            tags: this._tags,
            status: this._status,
            revision: this._revision,
            archived: this._archived,
            hasChildren: this._hasChildren,
            childDone: this._childDone,
            childTotal: this._childTotal,
            desc: this._desc !== undefined ? this._desc : undefined,
            needsInput: this._needsInput,
            next: this._next !== undefined ? this._next : undefined,
            reason: this._reason !== undefined ? this._reason : undefined,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined,
            root: this._root !== undefined ? this._root : undefined,
            ancestors: this._ancestors !== undefined ? this._ancestors : undefined,
            ancestorsOmitted: this._ancestorsOmitted !== undefined ? this._ancestorsOmitted : undefined,
            findingKind: this._findingKind !== undefined ? this._findingKind : undefined,
            blocking: this._blocking !== undefined ? this._blocking : undefined,
            affected: this._affected !== undefined ? this._affected : undefined,
            severity: this._severity !== undefined ? this._severity : undefined,
            assignee: this._assignee !== undefined ? this._assignee : undefined,
            blocks: this._blocks !== undefined ? this._blocks : undefined,
            blocksCount: this._blocksCount !== undefined ? this._blocksCount : undefined,
            disposition: this._disposition !== undefined ? this._disposition : undefined,
            context: this._context,
            continuations: this._continuations !== undefined ? this._continuations : undefined,
            flowState: this._flowState !== undefined ? this._flowState : undefined,
            waitKey: this._waitKey !== undefined ? this._waitKey : undefined,
            statusHistory: this._statusHistory !== undefined ? this._statusHistory : undefined
        };
    }

    public with(overrides: {lens?: string | undefined; verdict?: string | undefined; revisionReviewed?: string | undefined; project?: string; id?: string; parent?: string | undefined; type?: string; title?: string; tags?: Array<string>; status?: string; revision?: bigint; archived?: boolean; hasChildren?: boolean; childDone?: bigint; childTotal?: bigint; desc?: string | undefined; needsInput?: boolean; next?: string | undefined; reason?: string | undefined; recordedAt?: string | undefined; root?: TaskRef | undefined; ancestors?: Array<TaskRef> | undefined; ancestorsOmitted?: bigint | undefined; findingKind?: string | undefined; blocking?: boolean | undefined; affected?: string | undefined; severity?: string | undefined; assignee?: string | undefined; blocks?: Array<string> | undefined; blocksCount?: bigint | undefined; disposition?: string | undefined; context?: boolean; continuations?: Array<Continuation> | undefined; flowState?: string | undefined; waitKey?: string | undefined; statusHistory?: TaskStatusHistory | undefined}): TaskSummary {
        return new TaskSummary(
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'project' in overrides ? overrides.project! : this._project,
            'id' in overrides ? overrides.id! : this._id,
            'parent' in overrides ? overrides.parent! : this._parent,
            'type' in overrides ? overrides.type! : this._type,
            'title' in overrides ? overrides.title! : this._title,
            'tags' in overrides ? overrides.tags! : this._tags,
            'status' in overrides ? overrides.status! : this._status,
            'revision' in overrides ? overrides.revision! : this._revision,
            'archived' in overrides ? overrides.archived! : this._archived,
            'hasChildren' in overrides ? overrides.hasChildren! : this._hasChildren,
            'childDone' in overrides ? overrides.childDone! : this._childDone,
            'childTotal' in overrides ? overrides.childTotal! : this._childTotal,
            'desc' in overrides ? overrides.desc! : this._desc,
            'needsInput' in overrides ? overrides.needsInput! : this._needsInput,
            'next' in overrides ? overrides.next! : this._next,
            'reason' in overrides ? overrides.reason! : this._reason,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt,
            'root' in overrides ? overrides.root! : this._root,
            'ancestors' in overrides ? overrides.ancestors! : this._ancestors,
            'ancestorsOmitted' in overrides ? overrides.ancestorsOmitted! : this._ancestorsOmitted,
            'findingKind' in overrides ? overrides.findingKind! : this._findingKind,
            'blocking' in overrides ? overrides.blocking! : this._blocking,
            'affected' in overrides ? overrides.affected! : this._affected,
            'severity' in overrides ? overrides.severity! : this._severity,
            'assignee' in overrides ? overrides.assignee! : this._assignee,
            'blocks' in overrides ? overrides.blocks! : this._blocks,
            'blocksCount' in overrides ? overrides.blocksCount! : this._blocksCount,
            'disposition' in overrides ? overrides.disposition! : this._disposition,
            'context' in overrides ? overrides.context! : this._context,
            'continuations' in overrides ? overrides.continuations! : this._continuations,
            'flowState' in overrides ? overrides.flowState! : this._flowState,
            'waitKey' in overrides ? overrides.waitKey! : this._waitKey,
            'statusHistory' in overrides ? overrides.statusHistory! : this._statusHistory
        );
    }

    public static fromPlain(obj: {lens: string | undefined; verdict: string | undefined; revisionReviewed: string | undefined; project: string; id: string; parent: string | undefined; type: string; title: string; tags: Array<string>; status: string; revision: bigint; archived: boolean; hasChildren: boolean; childDone: bigint; childTotal: bigint; desc: string | undefined; needsInput: boolean; next: string | undefined; reason: string | undefined; recordedAt: string | undefined; root: TaskRef | undefined; ancestors: Array<TaskRef> | undefined; ancestorsOmitted: bigint | undefined; findingKind: string | undefined; blocking: boolean | undefined; affected: string | undefined; severity: string | undefined; assignee: string | undefined; blocks: Array<string> | undefined; blocksCount: bigint | undefined; disposition: string | undefined; context: boolean; continuations: Array<Continuation> | undefined; flowState: string | undefined; waitKey: string | undefined; statusHistory: TaskStatusHistory | undefined}): TaskSummary {
        return new TaskSummary(
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.project,
            obj.id,
            obj.parent,
            obj.type,
            obj.title,
            obj.tags,
            obj.status,
            obj.revision,
            obj.archived,
            obj.hasChildren,
            obj.childDone,
            obj.childTotal,
            obj.desc,
            obj.needsInput,
            obj.next,
            obj.reason,
            obj.recordedAt,
            obj.root,
            obj.ancestors,
            obj.ancestorsOmitted,
            obj.findingKind,
            obj.blocking,
            obj.affected,
            obj.severity,
            obj.assignee,
            obj.blocks,
            obj.blocksCount,
            obj.disposition,
            obj.context,
            obj.continuations,
            obj.flowState,
            obj.waitKey,
            obj.statusHistory
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskSummary.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskSummary.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskSummary'
    public baboonTypeIdentifier() {
        return TaskSummary.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskSummary.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskSummary.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskSummary.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskSummary_JsonCodec {
        return TaskSummary_JsonCodec.instance
    }
    public static binCodec(): TaskSummary_UEBACodec {
        return TaskSummary_UEBACodec.instance
    }
}

export class TaskSummary_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskSummary): unknown {
        if (this !== TaskSummary_JsonCodec.lazyInstance.value) {
          return TaskSummary_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "lens": value.lens === undefined ? null : value.lens,
            "verdict": value.verdict === undefined ? null : value.verdict,
            "revisionReviewed": value.revisionReviewed === undefined ? null : value.revisionReviewed,
            "project": value.project,
            "id": value.id,
            "parent": value.parent === undefined ? null : value.parent,
            "type": value.type_,
            "title": value.title,
            "tags": Array.from(value.tags),
            "status": value.status,
            "revision": value.revision.toString(),
            "archived": value.archived,
            "hasChildren": value.hasChildren,
            "childDone": value.childDone.toString(),
            "childTotal": value.childTotal.toString(),
            "desc": value.desc === undefined ? null : value.desc,
            "needsInput": value.needsInput,
            "next": value.next === undefined ? null : value.next,
            "reason": value.reason === undefined ? null : value.reason,
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
            "root": value.root === undefined ? null : TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, value.root),
            "ancestors": value.ancestors === undefined ? null : Array.from(value.ancestors).map(item => TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "ancestorsOmitted": value.ancestorsOmitted === undefined ? null : value.ancestorsOmitted.toString(),
            "findingKind": value.findingKind === undefined ? null : value.findingKind,
            "blocking": value.blocking === undefined ? null : value.blocking,
            "affected": value.affected === undefined ? null : value.affected,
            "severity": value.severity === undefined ? null : value.severity,
            "assignee": value.assignee === undefined ? null : value.assignee,
            "blocks": value.blocks === undefined ? null : Array.from(value.blocks),
            "blocksCount": value.blocksCount === undefined ? null : value.blocksCount.toString(),
            "disposition": value.disposition === undefined ? null : value.disposition,
            "context": value.context,
            "continuations": value.continuations === undefined ? null : Array.from(value.continuations).map(item => Continuation_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "flowState": value.flowState === undefined ? null : value.flowState,
            "waitKey": value.waitKey === undefined ? null : value.waitKey,
            "statusHistory": value.statusHistory === undefined ? null : TaskStatusHistory_JsonCodec.instance.encode(BaboonCodecContext.Default, value.statusHistory),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskSummary {
        if (this !== TaskSummary_JsonCodec .lazyInstance.value) {
            return TaskSummary_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskSummary (
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] as string,
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] as string,
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] as string,
            obj["project"] as string,
            obj["id"] as string,
            obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] as string,
            obj["type"] as string,
            obj["title"] as string,
            (obj["tags"] as unknown[]).map(item => item as string),
            obj["status"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["archived"] as boolean,
            obj["hasChildren"] as boolean,
            BaboonInt64.read(obj["childDone"], "i64/u64"),
            BaboonInt64.read(obj["childTotal"], "i64/u64"),
            obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] as string,
            obj["needsInput"] as boolean,
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] as string,
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
            obj["root"] === undefined || obj["root"] === null ? undefined : obj["root"] === undefined || obj["root"] === null ? undefined : TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["root"]),
            obj["ancestors"] === undefined || obj["ancestors"] === null ? undefined : obj["ancestors"] === undefined || obj["ancestors"] === null ? undefined : (obj["ancestors"] as unknown[]).map(item => TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["ancestorsOmitted"] === undefined || obj["ancestorsOmitted"] === null ? undefined : obj["ancestorsOmitted"] === undefined || obj["ancestorsOmitted"] === null ? undefined : BaboonInt64.read(obj["ancestorsOmitted"], "i64/u64"),
            obj["findingKind"] === undefined || obj["findingKind"] === null ? undefined : obj["findingKind"] === undefined || obj["findingKind"] === null ? undefined : obj["findingKind"] as string,
            obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] as boolean,
            obj["affected"] === undefined || obj["affected"] === null ? undefined : obj["affected"] === undefined || obj["affected"] === null ? undefined : obj["affected"] as string,
            obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] as string,
            obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] as string,
            obj["blocks"] === undefined || obj["blocks"] === null ? undefined : obj["blocks"] === undefined || obj["blocks"] === null ? undefined : (obj["blocks"] as unknown[]).map(item => item as string),
            obj["blocksCount"] === undefined || obj["blocksCount"] === null ? undefined : obj["blocksCount"] === undefined || obj["blocksCount"] === null ? undefined : BaboonInt64.read(obj["blocksCount"], "i64/u64"),
            obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] as string,
            obj["context"] as boolean,
            obj["continuations"] === undefined || obj["continuations"] === null ? undefined : obj["continuations"] === undefined || obj["continuations"] === null ? undefined : (obj["continuations"] as unknown[]).map(item => Continuation_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] as string,
            obj["waitKey"] === undefined || obj["waitKey"] === null ? undefined : obj["waitKey"] === undefined || obj["waitKey"] === null ? undefined : obj["waitKey"] as string,
            obj["statusHistory"] === undefined || obj["statusHistory"] === null ? undefined : obj["statusHistory"] === undefined || obj["statusHistory"] === null ? undefined : TaskStatusHistory_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["statusHistory"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskSummary_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskSummary_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskSummary'
    public baboonTypeIdentifier() {
        return TaskSummary_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskSummary_JsonCodec())
    public static get instance(): TaskSummary_JsonCodec {
        return TaskSummary_JsonCodec.lazyInstance.value
    }
}

export class TaskSummary_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskSummary, writer: BaboonBinWriter): void {
        if (this !== TaskSummary_UEBACodec.lazyInstance.value) {
            TaskSummary_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.lens === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.lens);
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
                if (value.verdict === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.verdict);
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
                if (value.revisionReviewed === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.revisionReviewed);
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
                BinTools.writeString(buffer, value.project);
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
                BinTools.writeString(buffer, value.id);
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
                BinTools.writeString(buffer, value.type_);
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
                BinTools.writeString(buffer, value.title);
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
                BinTools.writeI32(buffer, Array.from(value.tags).length);
            for (const item of value.tags) {
                BinTools.writeString(buffer, item);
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
                BinTools.writeString(buffer, value.status);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.archived);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.hasChildren);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.childDone);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.childTotal);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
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
                
                BinTools.writeBool(buffer, value.needsInput);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.next === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.next);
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
                if (value.reason === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.reason);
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
                if (value.recordedAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.recordedAt);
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
                TaskRef_UEBACodec.instance.encode(ctx, value.root, buffer);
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
                if (value.ancestors === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.ancestors).length);
                for (const item of value.ancestors) {
                    TaskRef_UEBACodec.instance.encode(ctx, item, buffer);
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
                if (value.ancestorsOmitted === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ancestorsOmitted);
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
                if (value.findingKind === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.findingKind);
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
                if (value.affected === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.affected);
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
                if (value.severity === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.severity);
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
                if (value.assignee === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.assignee);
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
                if (value.blocks === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.blocks).length);
                for (const item of value.blocks) {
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
                if (value.blocksCount === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.blocksCount);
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
                if (value.disposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.disposition);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.context);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.continuations === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, buffer);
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
                if (value.waitKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.waitKey);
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
                if (value.statusHistory === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TaskStatusHistory_UEBACodec.instance.encode(ctx, value.statusHistory, buffer);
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
            if (value.lens === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.lens);
            }
            if (value.verdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.verdict);
            }
            if (value.revisionReviewed === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.revisionReviewed);
            }
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.id);
            if (value.parent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parent);
            }
            BinTools.writeString(writer, value.type_);
            BinTools.writeString(writer, value.title);
            BinTools.writeI32(writer, Array.from(value.tags).length);
            for (const item of value.tags) {
                BinTools.writeString(writer, item);
            }
            BinTools.writeString(writer, value.status);
            BinTools.writeI64(writer, value.revision);
            BinTools.writeBool(writer, value.archived);
            BinTools.writeBool(writer, value.hasChildren);
            BinTools.writeI64(writer, value.childDone);
            BinTools.writeI64(writer, value.childTotal);
            if (value.desc === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.desc);
            }
            BinTools.writeBool(writer, value.needsInput);
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.next);
            }
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
            if (value.recordedAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.recordedAt);
            }
            if (value.root === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TaskRef_UEBACodec.instance.encode(ctx, value.root, writer);
            }
            if (value.ancestors === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.ancestors).length);
                for (const item of value.ancestors) {
                    TaskRef_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.ancestorsOmitted === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ancestorsOmitted);
            }
            if (value.findingKind === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.findingKind);
            }
            if (value.blocking === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.blocking);
            }
            if (value.affected === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.affected);
            }
            if (value.severity === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.severity);
            }
            if (value.assignee === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.assignee);
            }
            if (value.blocks === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.blocks).length);
                for (const item of value.blocks) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.blocksCount === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.blocksCount);
            }
            if (value.disposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.disposition);
            }
            BinTools.writeBool(writer, value.context);
            if (value.continuations === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.flowState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.flowState);
            }
            if (value.waitKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.waitKey);
            }
            if (value.statusHistory === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TaskStatusHistory_UEBACodec.instance.encode(ctx, value.statusHistory, writer);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskSummary {
        if (this !== TaskSummary_UEBACodec .lazyInstance.value) {
            return TaskSummary_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 29);
        if (ctx.useIndices && indexCount !== 29) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const lens = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const project = BinTools.readString(reader);
        const id = BinTools.readString(reader);
        const parent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const type_ = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        const tags = Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader));
        const status = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const archived = BinTools.readBool(reader);
        const hasChildren = BinTools.readBool(reader);
        const childDone = BinTools.readI64(reader);
        const childTotal = BinTools.readI64(reader);
        const desc = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const needsInput = BinTools.readBool(reader);
        const next = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const root = (BinTools.readByte(reader) === 0 ? undefined : TaskRef_UEBACodec.instance.decode(ctx, reader));
        const ancestors = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => TaskRef_UEBACodec.instance.decode(ctx, reader)));
        const ancestorsOmitted = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const findingKind = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const blocking = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const affected = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const severity = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const assignee = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const blocks = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const blocksCount = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const disposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const context = BinTools.readBool(reader);
        const continuations = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => Continuation_UEBACodec.instance.decode(ctx, reader)));
        const flowState = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const waitKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const statusHistory = (BinTools.readByte(reader) === 0 ? undefined : TaskStatusHistory_UEBACodec.instance.decode(ctx, reader));
        return new TaskSummary(
            lens,
            verdict,
            revisionReviewed,
            project,
            id,
            parent,
            type_,
            title,
            tags,
            status,
            revision,
            archived,
            hasChildren,
            childDone,
            childTotal,
            desc,
            needsInput,
            next,
            reason,
            recordedAt,
            root,
            ancestors,
            ancestorsOmitted,
            findingKind,
            blocking,
            affected,
            severity,
            assignee,
            blocks,
            blocksCount,
            disposition,
            context,
            continuations,
            flowState,
            waitKey,
            statusHistory,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskSummary_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskSummary_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskSummary'
    public baboonTypeIdentifier() {
        return TaskSummary_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskSummary_UEBACodec())
    public static get instance(): TaskSummary_UEBACodec {
        return TaskSummary_UEBACodec.lazyInstance.value
    }
}